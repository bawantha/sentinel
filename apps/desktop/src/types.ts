export type Scores = Record<string, number>;
export type ProviderKind = "openai" | "anthropic" | "bedrock" | "ollama";
export interface ProviderConfig {
  kind: ProviderKind;
  model: string;
  base_url?: string | null;
  api_key_env?: string | null;
  region?: string | null;
  stream?: boolean;
  max_tokens?: number;
}
export interface Gate {
  metric: string;
  min?: number | null;
  max?: number | null;
}
export interface RunConfig {
  name: string;
  provider: ProviderConfig;
  mode: "live" | "recorded";
  concurrency: number;
  repetitions: number;
  timeout_ms: number;
  gates: Gate[];
  system_prompt?: string | null;
  judge?: ProviderConfig | null;
  baseline_id?: string | null;
  max_regression?: number;
}
export interface Dataset {
  id: string;
  name: string;
  cases: TestCase[];
}
export interface TestCase {
  id: string;
  input: string;
  output?: string;
  expected_output?: string;
  contexts?: { id: string; text: string }[];
  security?: {
    forbid_pii?: boolean;
    forbidden_strings?: string[];
    allowed_tools?: string[];
  };
  tags?: string[];
}
export interface Performance {
  p50_latency_ms: number | null;
  p95_latency_ms: number | null;
  p99_latency_ms: number | null;
  throughput_rps: number | null;
  total_tokens: number;
  input_tokens: number;
  output_tokens: number;
  usage_reported_requests: number;
  successful_requests: number;
  failed_requests: number;
}
export interface RunSummary {
  id: string;
  name: string;
  dataset_id: string;
  started_at: string;
  status: "passed" | "failed" | "cancelled";
  provider: string;
  model: string;
  mode: "live" | "recorded";
  case_count: number;
  scores: Scores;
  performance: Performance;
}
export interface CaseResult {
  case_id: string;
  iteration: number;
  input: string;
  output: string;
  expected_output: string | null;
  contexts: { id: string; text: string }[];
  relevant_context_ids: string[] | null;
  security_policy: {
    forbid_pii: boolean;
    forbidden_strings: string[];
    allowed_tools: string[] | null;
  };
  observed_tools: string[];
  scores: Scores;
  latency_ms: number | null;
  ttft_ms: number | null;
  usage: { input: number; output: number; reported: boolean };
  findings: { category: string; message: string }[];
  error: string | null;
}
export interface RunReport {
  schema_version: number;
  id: string;
  name: string;
  dataset_id: string;
  started_at: string;
  duration_ms: number;
  config: RunConfig;
  status: RunSummary["status"];
  scores: Scores;
  performance: Performance;
  gates: (Gate & { value: number | null; passed: boolean })[];
  regressions: {
    metric: string;
    baseline: number;
    current: number | null;
    drop: number | null;
    passed: boolean;
  }[];
  cases: CaseResult[];
}
export interface Job {
  id: string;
  state: "running" | "completed" | "failed";
  run_id: string | null;
  error: string | null;
}
export type ExportFormat = "json" | "csv" | "markdown" | "html";
