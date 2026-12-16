use super::*;
use axum::{
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
type ApiResult<T> = std::result::Result<Json<T>, ApiError>;
pub struct ApiError(Error);
impl From<Error> for ApiError {
    fn from(e: Error) -> Self {
        Self(e)
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self.0 {
            Error::Config(_) => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (
            status,
            Json(serde_json::json!({"error":self.0.to_string()})),
        )
            .into_response()
    }
}

pub fn router(service: Arc<Service>) -> Router {
    Router::new()
        .route(
            "/api/health",
            get(|| async {
                Json(serde_json::json!({"name":"sentinel","version":env!("CARGO_PKG_VERSION")}))
            }),
        )
        .route("/api/runs", get(runs).post(start))
        .route("/api/runs/{id}", get(report))
        .route("/api/datasets", get(datasets).post(import))
        .route("/api/demo", post(demo))
        .route("/api/jobs/{id}", get(job))
        .route("/api/jobs/{id}/cancel", post(cancel))
        .route("/api/export/{id}/{format}", get(export))
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024))
        .layer(middleware::from_fn(guard))
        .with_state(service)
}
async fn guard(
    headers: HeaderMap,
    method: Method,
    request: axum::extract::Request,
    next: Next,
) -> Response {
    // The browser uses a same-origin Vite proxy; no CORS is granted. Host validation
    // prevents DNS rebinding, and a custom mutation header blocks cross-site forms.
    let host = headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let host = host.split(':').next().unwrap_or("");
    if !matches!(host, "localhost" | "127.0.0.1") {
        return StatusCode::FORBIDDEN.into_response();
    }
    if let Some(origin) = headers.get("origin").and_then(|v| v.to_str().ok()) {
        if ![
            "http://localhost:1420",
            "http://127.0.0.1:1420",
            "http://localhost:8787",
            "http://127.0.0.1:8787",
        ]
        .contains(&origin)
        {
            return StatusCode::FORBIDDEN.into_response();
        }
    }
    if method != Method::GET
        && headers
            .get("x-sentinel-client")
            .and_then(|v| v.to_str().ok())
            != Some("dashboard")
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(request).await
}
async fn runs(State(s): State<Arc<Service>>) -> ApiResult<Vec<RunSummary>> {
    Ok(Json(s.repository.list_runs(1000)?))
}
async fn datasets(State(s): State<Arc<Service>>) -> ApiResult<Vec<Dataset>> {
    Ok(Json(s.repository.list_datasets()?))
}
async fn report(State(s): State<Arc<Service>>, Path(id): Path<String>) -> ApiResult<RunReport> {
    Ok(Json(
        s.repository
            .get_run(&id)?
            .ok_or_else(|| Error::Config("Run not found".into()))?,
    ))
}
async fn start(State(s): State<Arc<Service>>, Json(request): Json<StartRun>) -> ApiResult<Job> {
    Ok(Json(s.start(request)?))
}
async fn import(
    State(s): State<Arc<Service>>,
    Json(dataset): Json<Dataset>,
) -> ApiResult<serde_json::Value> {
    s.repository.save_dataset(&dataset)?;
    Ok(Json(serde_json::json!({"ok":true})))
}
async fn demo(State(s): State<Arc<Service>>) -> ApiResult<Dataset> {
    Ok(Json(s.demo()?))
}
async fn job(State(s): State<Arc<Service>>, Path(id): Path<String>) -> ApiResult<Job> {
    Ok(Json(s.job(&id)?))
}
async fn cancel(
    State(s): State<Arc<Service>>,
    Path(id): Path<String>,
) -> ApiResult<serde_json::Value> {
    s.cancel(&id)?;
    Ok(Json(serde_json::json!({"ok":true})))
}
async fn export(
    State(s): State<Arc<Service>>,
    Path((id, format)): Path<(String, String)>,
) -> std::result::Result<String, ApiError> {
    let report = s
        .repository
        .get_run(&id)?
        .ok_or_else(|| Error::Config("Run not found".into()))?;
    Ok(sentinel_engine::export::render(&report, &format)?)
}
