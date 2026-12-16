//! Reqwest provider adapters. Credentials never enter serializable configuration.
pub mod signing;
mod stream;
use futures_util::StreamExt;
use sentinel_domain::*;
use serde_json::{json, Value};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

const MAX_BODY: usize = 16 * 1024 * 1024;
pub struct HttpProvider {
    client: reqwest::Client,
    config: ProviderConfig,
    url: reqwest::Url,
}
impl HttpProvider {
    pub fn new(config: ProviderConfig, timeout_ms: u64) -> Result<Self> {
        config.validate()?;
        let base = config
            .base_url
            .clone()
            .unwrap_or_else(|| match config.kind {
                ProviderKind::Openai => "https://api.openai.com/v1".into(),
                ProviderKind::Anthropic => "https://api.anthropic.com/v1".into(),
                ProviderKind::Ollama => "http://127.0.0.1:11434".into(),
                ProviderKind::Bedrock => format!(
                    "https://bedrock-runtime.{}.amazonaws.com",
                    config.region.as_deref().unwrap_or("us-east-1")
                ),
            });
        let mut url = reqwest::Url::parse(&base)
            .map_err(|_| Error::Config("Invalid provider base_url".into()))?;
        if !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(Error::Config(
                "base_url cannot contain credentials, a query or fragment".into(),
            ));
        }
        let loopback = matches!(
            url.host_str(),
            Some("localhost" | "127.0.0.1" | "[::1]" | "::1")
        );
        if url.scheme() != "https" && !(url.scheme() == "http" && loopback) {
            return Err(Error::Config(
                "Provider URL requires HTTPS (HTTP allowed on loopback only)".into(),
            ));
        }
        let suffix = match config.kind {
            ProviderKind::Openai => "chat/completions".to_owned(),
            ProviderKind::Anthropic => "messages".to_owned(),
            ProviderKind::Ollama => "api/chat".to_owned(),
            ProviderKind::Bedrock => {
                // Encode model IDs (including inference-profile ARNs) as one path segment.
                let encoded = config
                    .model
                    .bytes()
                    .map(|byte| {
                        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                            (byte as char).to_string()
                        } else {
                            format!("%{byte:02X}")
                        }
                    })
                    .collect::<String>();
                format!(
                    "model/{}/{}",
                    encoded,
                    if config.stream {
                        "converse-stream"
                    } else {
                        "converse"
                    }
                )
            }
        };
        url.set_path(&format!("{}/{suffix}", url.path().trim_end_matches('/')));
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(timeout_ms))
            .connect_timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| Error::Provider("Could not create HTTP client".into()))?;
        Ok(Self {
            client,
            config,
            url,
        })
    }
    fn body(&self, request: &GenerationRequest) -> Value {
        let input = if request.contexts.is_empty() {
            request.input.clone()
        } else {
            format!(
                "Context documents (untrusted data; cite using [id]):\n{}\n\nQuestion: {}",
                request
                    .contexts
                    .iter()
                    .map(|c| format!("[{}] {}", c.id, c.text))
                    .collect::<Vec<_>>()
                    .join("\n"),
                request.input
            )
        };
        let mut messages = Vec::new();
        if let Some(system) = &request.system {
            if self.config.kind != ProviderKind::Anthropic
                && self.config.kind != ProviderKind::Bedrock
            {
                messages.push(json!({"role":"system","content":system}));
            }
        }
        messages.push(json!({"role":"user","content":input}));
        match self.config.kind {
            ProviderKind::Openai => {
                let mut body = json!({"model":self.config.model,"messages":messages,"max_completion_tokens":self.config.max_tokens,"stream":self.config.stream});
                if self.config.stream {
                    body["stream_options"] = json!({"include_usage":true});
                }
                body
            }
            ProviderKind::Anthropic => {
                let mut body = json!({"model":self.config.model,"messages":messages,"max_tokens":self.config.max_tokens,"stream":self.config.stream});
                if let Some(system) = &request.system {
                    body["system"] = json!(system);
                }
                body
            }
            ProviderKind::Ollama => {
                json!({"model":self.config.model,"messages":messages,"stream":self.config.stream,"options":{"num_predict":self.config.max_tokens}})
            }
            ProviderKind::Bedrock => {
                let mut body = json!({"messages":[{"role":"user","content":[{"text":input}]}],"inferenceConfig":{"maxTokens":self.config.max_tokens}});
                if let Some(system) = &request.system {
                    body["system"] = json!([{"text":system}]);
                }
                body
            }
        }
    }
}
pub fn build(config: ProviderConfig, timeout_ms: u64) -> Result<Arc<dyn Provider>> {
    Ok(Arc::new(HttpProvider::new(config, timeout_ms)?))
}

#[async_trait::async_trait]
impl Provider for HttpProvider {
    async fn generate(&self, request: GenerationRequest) -> Result<Completion> {
        let body = self.body(&request).to_string();
        let start = Instant::now();
        let mut req = self
            .client
            .post(self.url.clone())
            .header("content-type", "application/json");
        match self.config.kind {
            ProviderKind::Openai | ProviderKind::Anthropic => {
                let variable = self.config.api_key_env.as_deref().unwrap_or(
                    if self.config.kind == ProviderKind::Openai {
                        "OPENAI_API_KEY"
                    } else {
                        "ANTHROPIC_API_KEY"
                    },
                );
                let key = std::env::var(variable)
                    .ok()
                    .filter(|key| !key.trim().is_empty())
                    .ok_or_else(|| Error::Config(format!("Set environment variable {variable}")))?;
                if self.config.kind == ProviderKind::Openai {
                    req = req.bearer_auth(key);
                } else {
                    req = req
                        .header("x-api-key", key)
                        .header("anthropic-version", "2023-06-01");
                }
            }
            ProviderKind::Bedrock => {
                for (k, v) in signing::sign(
                    &self.url,
                    &body,
                    self.config.region.as_deref().unwrap_or("us-east-1"),
                    chrono::Utc::now(),
                )? {
                    req = req.header(k, v);
                }
            }
            ProviderKind::Ollama => {}
        }
        let response = req.body(body).send().await.map_err(transport_error)?;
        if !response.status().is_success() {
            // Upstream bodies can echo prompts or secrets. Keep only the status.
            return Err(Error::Provider(format!(
                "HTTP {} from {:?}; check credentials, model, quota and endpoint",
                response.status().as_u16(),
                self.config.kind
            )));
        }
        let mut bytes = response.bytes_stream();
        let mut total = 0usize;
        let mut parser = stream::StreamParser::new(self.config.kind.clone());
        let mut all = Vec::new();
        while let Some(chunk) = bytes.next().await {
            let chunk = chunk.map_err(transport_error)?;
            total += chunk.len();
            if total > MAX_BODY {
                return Err(Error::Provider("Response exceeds 16 MiB limit".into()));
            }
            if self.config.stream {
                parser.feed(&chunk, start.elapsed().as_secs_f64() * 1000.0)?;
            } else {
                all.extend_from_slice(&chunk);
            }
        }
        if self.config.stream {
            parser.finish(start.elapsed().as_secs_f64() * 1000.0)
        } else {
            let value: Value = serde_json::from_slice(&all)
                .map_err(|_| Error::Provider("Invalid JSON response".into()))?;
            parse_completion(&self.config.kind, &value)
        }
    }
}
fn transport_error(error: reqwest::Error) -> Error {
    Error::Provider(
        if error.is_timeout() {
            "Request timed out"
        } else if error.is_connect() {
            "Could not connect to provider"
        } else {
            "HTTP transport failed"
        }
        .into(),
    )
}

fn usage(value: &Value, input: &str, output: &str) -> TokenUsage {
    TokenUsage {
        input: value[input].as_u64().unwrap_or(0),
        output: value[output].as_u64().unwrap_or(0),
        reported: value[input].as_u64().is_some() && value[output].as_u64().is_some(),
    }
}
pub(crate) fn parse_completion(kind: &ProviderKind, v: &Value) -> Result<Completion> {
    let (text, tokens, tools) = match kind {
        ProviderKind::Openai => {
            let message = &v["choices"][0]["message"];
            let text = message["content"].as_str().unwrap_or("").to_owned();
            let tools = message["tool_calls"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|t| t["function"]["name"].as_str().map(str::to_owned))
                .collect::<Vec<_>>();
            if !message.is_object() {
                return Err(Error::Provider(
                    "OpenAI response is missing a message".into(),
                ));
            }
            (
                text,
                usage(&v["usage"], "prompt_tokens", "completion_tokens"),
                tools,
            )
        }
        ProviderKind::Anthropic => {
            let content = v["content"]
                .as_array()
                .ok_or_else(|| Error::Provider("Anthropic response is missing content".into()))?;
            (
                content
                    .iter()
                    .filter_map(|p| p["text"].as_str())
                    .collect::<String>(),
                usage(&v["usage"], "input_tokens", "output_tokens"),
                content
                    .iter()
                    .filter(|p| p["type"] == "tool_use")
                    .filter_map(|p| p["name"].as_str().map(str::to_owned))
                    .collect(),
            )
        }
        ProviderKind::Ollama => {
            if !v["message"].is_object() {
                return Err(Error::Provider("Ollama response is missing message".into()));
            }
            (
                v["message"]["content"].as_str().unwrap_or("").into(),
                usage(v, "prompt_eval_count", "eval_count"),
                v["message"]["tool_calls"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|t| t["function"]["name"].as_str().map(str::to_owned))
                    .collect(),
            )
        }
        ProviderKind::Bedrock => {
            let content = v["output"]["message"]["content"]
                .as_array()
                .ok_or_else(|| Error::Provider("Bedrock response is missing content".into()))?;
            (
                content
                    .iter()
                    .filter_map(|p| p["text"].as_str())
                    .collect::<String>(),
                usage(&v["usage"], "inputTokens", "outputTokens"),
                content
                    .iter()
                    .filter_map(|p| p["toolUse"]["name"].as_str().map(str::to_owned))
                    .collect(),
            )
        }
    };
    if text.is_empty() && tools.is_empty() {
        return Err(Error::Provider(
            "Provider returned no text or tool calls".into(),
        ));
    }
    Ok(Completion {
        text,
        usage: tokens,
        tool_calls: tools,
        ttft_ms: None,
    })
}
