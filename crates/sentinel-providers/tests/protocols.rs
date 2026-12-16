//! Real local HTTP fixtures exercise request construction and transport parsing.
use axum::{
    body::Body,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::post,
    Json, Router,
};
use sentinel_domain::*;
use sentinel_providers::HttpProvider;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, Once};

#[derive(Clone)]
struct Fixture {
    body: Vec<u8>,
    content_type: &'static str,
    status: StatusCode,
    captured: Arc<Mutex<Option<(HeaderMap, Value)>>>,
}
async fn handler(
    State(f): State<Fixture>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    *f.captured.lock().expect("fixture mutex") = Some((headers, body));
    Response::builder()
        .status(f.status)
        .header("content-type", f.content_type)
        .body(Body::from(f.body))
        .expect("response")
}
async fn fixture(
    kind: ProviderKind,
    stream: bool,
    body: Vec<u8>,
    content_type: &'static str,
    status: StatusCode,
) -> (HttpProvider, Fixture, tokio::task::JoinHandle<()>) {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        std::env::set_var("SENTINEL_FIXTURE_KEY", "fixture-not-a-credential");
        std::env::set_var("AWS_ACCESS_KEY_ID", "FIXTURE_ACCESS");
        std::env::set_var("AWS_SECRET_ACCESS_KEY", "fixture-not-a-credential");
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind fixture");
    let port = listener.local_addr().expect("address").port();
    let state = Fixture {
        body,
        content_type,
        status,
        captured: Arc::new(Mutex::new(None)),
    };
    let app = Router::new()
        .route("/{*path}", post(handler))
        .with_state(state.clone());
    let task = tokio::spawn(async move {
        axum::serve(listener, app).await.expect("fixture server");
    });
    let provider = HttpProvider::new(
        ProviderConfig {
            kind,
            model: "fixture-model".into(),
            base_url: Some(format!("http://127.0.0.1:{port}")),
            api_key_env: Some("SENTINEL_FIXTURE_KEY".into()),
            region: Some("us-east-1".into()),
            stream,
            max_tokens: 32,
        },
        2000,
    )
    .expect("provider");
    (provider, state, task)
}
fn request() -> GenerationRequest {
    GenerationRequest {
        input: "What is the capital?".into(),
        system: Some("Answer accurately".into()),
        contexts: vec![Context {
            id: "doc".into(),
            text: "Paris is the capital.".into(),
        }],
    }
}

#[tokio::test]
async fn openai_json_and_authorization() {
    let(p,f,task)=fixture(ProviderKind::Openai,false,json!({"choices":[{"message":{"content":"Paris","tool_calls":[{"function":{"name":"search"}}]}}],"usage":{"prompt_tokens":10,"completion_tokens":2}}).to_string().into_bytes(),"application/json",StatusCode::OK).await;
    let c = p.generate(request()).await.expect("completion");
    assert_eq!(c.text, "Paris");
    assert_eq!(c.usage.input, 10);
    assert!(c.usage.reported);
    assert_eq!(c.tool_calls, vec!["search"]);
    let captured = f.captured.lock().expect("capture");
    let (headers, body) = captured.as_ref().expect("request");
    assert_eq!(headers["authorization"], "Bearer fixture-not-a-credential");
    assert_eq!(body["messages"][0]["role"], "system");
    assert!(body["messages"][1]["content"]
        .as_str()
        .expect("input")
        .contains("[doc]"));
    task.abort();
}
#[tokio::test]
async fn anthropic_json_and_system_field() {
    let(p,f,task)=fixture(ProviderKind::Anthropic,false,json!({"content":[{"type":"text","text":"Paris"},{"type":"tool_use","name":"search"}],"usage":{"input_tokens":12,"output_tokens":3}}).to_string().into_bytes(),"application/json",StatusCode::OK).await;
    let c = p.generate(request()).await.expect("completion");
    assert_eq!(c.text, "Paris");
    let captured = f.captured.lock().expect("capture");
    let (headers, body) = captured.as_ref().expect("request");
    assert_eq!(headers["anthropic-version"], "2023-06-01");
    assert_eq!(body["system"], "Answer accurately");
    assert_eq!(body["messages"][0]["role"], "user");
    task.abort();
}
#[tokio::test]
async fn ollama_ndjson_stream() {
    let body = format!(
        "{}\n{}\n",
        json!({"message":{"content":"Pa"},"done":false}),
        json!({"message":{"content":"ris"},"done":true,"prompt_eval_count":10,"eval_count":2})
    );
    let (p, _, task) = fixture(
        ProviderKind::Ollama,
        true,
        body.into_bytes(),
        "application/x-ndjson",
        StatusCode::OK,
    )
    .await;
    let c = p.generate(request()).await.expect("completion");
    assert_eq!(c.text, "Paris");
    assert!(c.ttft_ms.is_some());
    assert!(c.usage.reported);
    task.abort();
}
#[tokio::test]
async fn openai_sse_usage() {
    let body = format!(
        "data: {}\n\ndata: {}\n\ndata: [DONE]\n\n",
        json!({"choices":[{"delta":{"content":"Paris"}}]}),
        json!({"choices":[],"usage":{"prompt_tokens":8,"completion_tokens":1}})
    );
    let (p, _, task) = fixture(
        ProviderKind::Openai,
        true,
        body.into_bytes(),
        "text/event-stream",
        StatusCode::OK,
    )
    .await;
    let c = p.generate(request()).await.expect("completion");
    assert_eq!(c.text, "Paris");
    assert_eq!(c.usage.output, 1);
    assert!(c.ttft_ms.is_some());
    task.abort();
}
#[tokio::test]
async fn anthropic_sse_merges_usage() {
    let events = [
        json!({"type":"message_start","message":{"usage":{"input_tokens":9,"output_tokens":0}}}),
        json!({"type":"content_block_delta","delta":{"text":"Paris"}}),
        json!({"type":"message_delta","usage":{"output_tokens":2}}),
        json!({"type":"message_stop"}),
    ];
    let body = events
        .iter()
        .map(|v| format!("data: {v}\n\n"))
        .collect::<String>();
    let (p, _, task) = fixture(
        ProviderKind::Anthropic,
        true,
        body.into_bytes(),
        "text/event-stream",
        StatusCode::OK,
    )
    .await;
    let c = p.generate(request()).await.expect("completion");
    assert_eq!(c.usage.input, 9);
    assert_eq!(c.usage.output, 2);
    assert!(c.usage.reported);
    task.abort();
}
#[tokio::test]
async fn bedrock_json_is_signed() {
    let(p,f,task)=fixture(ProviderKind::Bedrock,false,json!({"output":{"message":{"content":[{"text":"Paris"}]}},"usage":{"inputTokens":10,"outputTokens":1}}).to_string().into_bytes(),"application/json",StatusCode::OK).await;
    let c = p.generate(request()).await.expect("completion");
    assert_eq!(c.text, "Paris");
    let captured = f.captured.lock().expect("capture");
    let (headers, body) = captured.as_ref().expect("request");
    assert!(headers["authorization"]
        .to_str()
        .expect("auth")
        .starts_with("AWS4-HMAC-SHA256 Credential=FIXTURE_ACCESS/"));
    assert_eq!(body["inferenceConfig"]["maxTokens"], 32);
    task.abort();
}
fn event_frame(event: &str, payload: Value) -> Vec<u8> {
    let mut headers = Vec::new();
    for (name, value) in [
        (":message-type", "event"),
        (":event-type", event),
        (":content-type", "application/json"),
    ] {
        headers.push(name.len() as u8);
        headers.extend_from_slice(name.as_bytes());
        headers.push(7);
        headers.extend_from_slice(&(value.len() as u16).to_be_bytes());
        headers.extend_from_slice(value.as_bytes());
    }
    let body = payload.to_string();
    let len = 16 + headers.len() + body.len();
    let mut frame = Vec::new();
    frame.extend_from_slice(&(len as u32).to_be_bytes());
    frame.extend_from_slice(&(headers.len() as u32).to_be_bytes());
    frame.extend_from_slice(&crc32fast::hash(&frame).to_be_bytes());
    frame.extend_from_slice(&headers);
    frame.extend_from_slice(body.as_bytes());
    frame.extend_from_slice(&crc32fast::hash(&frame).to_be_bytes());
    frame
}
#[tokio::test]
async fn bedrock_eventstream_checksums_and_usage() {
    let body = [
        event_frame(
            "contentBlockDelta",
            json!({"delta":{"text":"Paris"},"contentBlockIndex":0}),
        ),
        event_frame("messageStop", json!({"stopReason":"end_turn"})),
        event_frame(
            "metadata",
            json!({"usage":{"inputTokens":10,"outputTokens":2}}),
        ),
    ]
    .concat();
    let (p, _, task) = fixture(
        ProviderKind::Bedrock,
        true,
        body,
        "application/vnd.amazon.eventstream",
        StatusCode::OK,
    )
    .await;
    let c = p.generate(request()).await.expect("completion");
    assert_eq!(c.text, "Paris");
    assert_eq!(c.usage.output, 2);
    assert!(c.usage.reported);
    task.abort();
}
#[tokio::test]
async fn upstream_error_does_not_echo_body() {
    let (p, _, task) = fixture(
        ProviderKind::Ollama,
        false,
        b"SECRET_BODY_DO_NOT_ECHO".to_vec(),
        "text/plain",
        StatusCode::UNAUTHORIZED,
    )
    .await;
    let error = p
        .generate(request())
        .await
        .expect_err("failure")
        .to_string();
    assert!(error.contains("401"));
    assert!(!error.contains("SECRET_BODY"));
    task.abort();
}
#[test]
fn rejects_insecure_remote_endpoint() {
    let config = ProviderConfig {
        kind: ProviderKind::Openai,
        model: "fixture".into(),
        base_url: Some("http://example.org".into()),
        api_key_env: None,
        region: None,
        stream: false,
        max_tokens: 32,
    };
    assert!(HttpProvider::new(config, 2000).is_err());
}
