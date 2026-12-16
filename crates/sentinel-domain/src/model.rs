use crate::{config::invalid, InputMode, Result, RunConfig};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    Relevance,
    Faithfulness,
    Hallucination,
    RetrievalPrecision,
    RetrievalRecall,
    CitationCoverage,
    Security,
    JudgeRelevance,
    JudgeFaithfulness,
    P50LatencyMs,
    P95LatencyMs,
    P99LatencyMs,
    ThroughputRps,
    ErrorRate,
}
impl Metric {
    pub fn is_quality(self) -> bool {
        !matches!(
            self,
            Self::P50LatencyMs
                | Self::P95LatencyMs
                | Self::P99LatencyMs
                | Self::ThroughputRps
                | Self::ErrorRate
        )
    }
    pub fn higher_is_better(self) -> bool {
        !matches!(
            self,
            Self::Hallucination
                | Self::ErrorRate
                | Self::P50LatencyMs
                | Self::P95LatencyMs
                | Self::P99LatencyMs
        )
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Context {
    pub id: String,
    pub text: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SecurityPolicy {
    #[serde(default)]
    pub forbid_pii: bool,
    #[serde(default)]
    pub forbidden_strings: Vec<String>,
    #[serde(default)]
    pub allowed_tools: Option<Vec<String>>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestCase {
    pub id: String,
    pub input: String,
    #[serde(default)]
    pub expected_output: Option<String>,
    #[serde(default)]
    pub output: Option<String>,
    #[serde(default)]
    pub contexts: Vec<Context>,
    /// None means no retrieval labels; Some([]) labels all retrieved documents irrelevant.
    #[serde(default)]
    pub relevant_context_ids: Option<Vec<String>>,
    #[serde(default)]
    pub security: SecurityPolicy,
    #[serde(default)]
    pub observed_tools: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dataset {
    pub id: String,
    pub name: String,
    pub cases: Vec<TestCase>,
}
impl Dataset {
    pub fn validate(&self) -> Result<()> {
        if self.id.trim().is_empty() || self.id.len() > 200 || self.name.trim().is_empty() {
            return invalid("dataset id and name are required (id max 200 characters)");
        }
        if self.cases.is_empty() || self.cases.len() > 10_000 {
            return invalid("dataset requires 1–10000 cases");
        }
        let mut ids = BTreeSet::new();
        for case in &self.cases {
            if case.id.is_empty() || !ids.insert(&case.id) {
                return invalid("case IDs must be nonempty and unique");
            }
            if case.input.trim().is_empty() || case.input.len() > 1_000_000 {
                return invalid("case input must contain 1–1000000 bytes");
            }
            let mut context_ids = BTreeSet::new();
            for context in &case.contexts {
                if context.id.is_empty()
                    || context.id.len() > 200
                    || context.id.contains(['[', ']', '\n', '\r'])
                    || !context_ids.insert(&context.id)
                {
                    return invalid("context IDs must be nonempty and unique within a case");
                }
            }
            if let Some(relevant) = &case.relevant_context_ids {
                if relevant.iter().collect::<BTreeSet<_>>().len() != relevant.len() {
                    return invalid("relevant_context_ids must be unique");
                }
            }
            if case
                .security
                .forbidden_strings
                .iter()
                .any(|s| s.trim().is_empty())
            {
                return invalid("forbidden strings cannot be empty");
            }
        }
        Ok(())
    }
    pub fn fingerprint(&self) -> Result<String> {
        let mut golden =
            serde_json::to_value(self).map_err(|e| crate::Error::Config(e.to_string()))?;
        if let Some(cases) = golden["cases"].as_array_mut() {
            for case in cases {
                if let Some(fields) = case.as_object_mut() {
                    // Observations belong to the candidate, not the golden specification.
                    fields.remove("output");
                    fields.remove("observed_tools");
                }
            }
        }
        let bytes = serde_json::to_vec(&golden).map_err(|e| crate::Error::Config(e.to_string()))?;
        Ok(hex::encode(Sha256::digest(bytes)))
    }
}

#[derive(Clone, Debug)]
pub struct GenerationRequest {
    pub input: String,
    pub system: Option<String>,
    pub contexts: Vec<Context>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TokenUsage {
    pub input: u64,
    pub output: u64,
    pub reported: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Completion {
    pub text: String,
    pub usage: TokenUsage,
    pub ttft_ms: Option<f64>,
    pub tool_calls: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Finding {
    pub category: String,
    pub message: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CaseResult {
    pub case_id: String,
    pub iteration: usize,
    pub input: String,
    pub expected_output: Option<String>,
    pub output: String,
    pub contexts: Vec<Context>,
    pub relevant_context_ids: Option<Vec<String>>,
    pub security_policy: SecurityPolicy,
    pub observed_tools: Vec<String>,
    pub latency_ms: Option<f64>,
    pub ttft_ms: Option<f64>,
    pub usage: TokenUsage,
    pub scores: BTreeMap<Metric, f64>,
    pub findings: Vec<Finding>,
    pub error: Option<String>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Performance {
    pub p50_latency_ms: Option<f64>,
    pub p95_latency_ms: Option<f64>,
    pub p99_latency_ms: Option<f64>,
    pub throughput_rps: Option<f64>,
    pub total_tokens: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub usage_reported_requests: usize,
    pub successful_requests: usize,
    pub failed_requests: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GateResult {
    pub metric: Metric,
    pub value: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub passed: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Regression {
    pub metric: Metric,
    pub baseline: f64,
    pub current: Option<f64>,
    pub drop: Option<f64>,
    pub passed: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Passed,
    Failed,
    Cancelled,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunReport {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub dataset_id: String,
    pub dataset_hash: String,
    pub started_at: DateTime<Utc>,
    pub duration_ms: f64,
    pub config: RunConfig,
    pub status: RunStatus,
    pub scores: BTreeMap<Metric, f64>,
    pub performance: Performance,
    pub gates: Vec<GateResult>,
    pub regressions: Vec<Regression>,
    pub cases: Vec<CaseResult>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunSummary {
    pub id: String,
    pub name: String,
    pub dataset_id: String,
    pub started_at: DateTime<Utc>,
    pub status: RunStatus,
    pub provider: String,
    pub model: String,
    pub mode: InputMode,
    pub case_count: usize,
    pub scores: BTreeMap<Metric, f64>,
    pub performance: Performance,
}
impl From<&RunReport> for RunSummary {
    fn from(run: &RunReport) -> Self {
        Self {
            id: run.id.clone(),
            name: run.name.clone(),
            dataset_id: run.dataset_id.clone(),
            started_at: run.started_at,
            status: run.status.clone(),
            provider: format!("{:?}", run.config.provider.kind).to_lowercase(),
            model: run.config.provider.model.clone(),
            mode: run.config.mode.clone(),
            case_count: run.cases.len(),
            scores: run.scores.clone(),
            performance: run.performance.clone(),
        }
    }
}
