use crate::{Dataset, Error, Metric, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    Openai,
    Anthropic,
    Bedrock,
    Ollama,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProviderConfig {
    pub kind: ProviderKind,
    pub model: String,
    #[serde(default)]
    pub base_url: Option<String>,
    /// The environment variable name, never the credential value.
    #[serde(default)]
    pub api_key_env: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub stream: bool,
    #[serde(default = "default_tokens")]
    pub max_tokens: u32,
}
fn default_tokens() -> u32 {
    1024
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum InputMode {
    #[default]
    Live,
    Recorded,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gate {
    pub metric: Metric,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunConfig {
    pub name: String,
    pub provider: ProviderConfig,
    #[serde(default)]
    pub mode: InputMode,
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
    #[serde(default = "default_repetitions")]
    pub repetitions: usize,
    #[serde(default = "default_timeout")]
    pub timeout_ms: u64,
    #[serde(default)]
    pub system_prompt: Option<String>,
    #[serde(default)]
    pub gates: Vec<Gate>,
    #[serde(default)]
    pub judge: Option<ProviderConfig>,
    #[serde(default)]
    pub baseline_id: Option<String>,
    #[serde(default = "default_regression")]
    pub max_regression: f64,
}
fn default_concurrency() -> usize {
    4
}
fn default_repetitions() -> usize {
    1
}
fn default_timeout() -> u64 {
    60_000
}
fn default_regression() -> f64 {
    0.05
}

impl RunConfig {
    pub fn validate(&self, dataset: &Dataset) -> Result<()> {
        dataset.validate()?;
        let dataset_bytes = serde_json::to_vec(dataset)
            .map_err(|e| Error::Config(e.to_string()))?
            .len();
        if dataset_bytes.saturating_mul(self.repetitions) > 128 * 1024 * 1024 {
            return invalid("repeated dataset evidence exceeds the 128 MiB run input limit");
        }
        if self.name.trim().is_empty() || self.name.len() > 200 {
            return invalid("name must contain 1–200 characters");
        }
        if !(1..=256).contains(&self.concurrency) {
            return invalid("concurrency must be between 1 and 256");
        }
        if !(1..=1000).contains(&self.repetitions)
            || dataset.cases.len().saturating_mul(self.repetitions) > 100_000
        {
            return invalid("run must contain at most 100,000 requests and 1–1000 repetitions");
        }
        if !(100..=600_000).contains(&self.timeout_ms) {
            return invalid("timeout_ms must be between 100 and 600000");
        }
        if !self.max_regression.is_finite() || !(0.0..=1.0).contains(&self.max_regression) {
            return invalid("max_regression must be in [0, 1]");
        }
        self.provider.validate()?;
        if let Some(judge) = &self.judge {
            judge.validate()?;
        }
        if self.mode == InputMode::Recorded && dataset.cases.iter().any(|c| c.output.is_none()) {
            return invalid("recorded mode requires output on every case");
        }
        let mut seen = BTreeSet::new();
        for gate in &self.gates {
            if !seen.insert(gate.metric) {
                return invalid("duplicate gate metric");
            }
            if gate.min.is_none() && gate.max.is_none() {
                return invalid("gate requires min or max");
            }
            for value in [gate.min, gate.max].into_iter().flatten() {
                if !value.is_finite()
                    || value < 0.0
                    || ((gate.metric.is_quality() || gate.metric == Metric::ErrorRate)
                        && value > 1.0)
                {
                    return invalid(
                        "gate bounds must be nonnegative, finite, and in [0,1] for quality metrics",
                    );
                }
            }
            if matches!((gate.min,gate.max),(Some(min),Some(max)) if min>max) {
                return invalid("gate min exceeds max");
            }
            if self.mode == InputMode::Recorded
                && !gate.metric.is_quality()
                && gate.metric != Metric::ErrorRate
            {
                return invalid("performance gates require live requests");
            }
        }
        Ok(())
    }
}
impl ProviderConfig {
    pub fn validate(&self) -> Result<()> {
        if self.model.trim().is_empty() || self.model.len() > 300 {
            return invalid("model must contain 1–300 characters");
        }
        if self.max_tokens == 0 || self.max_tokens > 1_000_000 {
            return invalid("max_tokens must be between 1 and 1000000");
        }
        if let Some(name) = &self.api_key_env {
            if name.is_empty()
                || !name
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            {
                return invalid("api_key_env must be an uppercase environment variable name");
            }
        }
        Ok(())
    }
}
pub fn invalid<T>(message: &str) -> Result<T> {
    Err(Error::Config(message.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unknown_config_fields() {
        assert!(serde_yaml::from_str::<ProviderConfig>(
            "kind: openai\nmodel: example\napi_key: secret"
        )
        .is_err());
    }
}
