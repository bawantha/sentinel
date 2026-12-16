use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use sentinel_service::{http::router, Service};
use std::sync::Arc;
use tower::ServiceExt;

#[tokio::test]
async fn loopback_api_checks_host_and_mutation_header() {
    let service = Arc::new(Service::new(Arc::new(
        sentinel_store::SqliteStore::open(":memory:").expect("store"),
    )));
    let app = router(service);
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .header("host", "evil.example")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .header("host", "127.0.0.1:8787")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/demo")
                .header("host", "127.0.0.1:8787")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/demo")
                .header("host", "127.0.0.1:8787")
                .header("x-sentinel-client", "dashboard")
                .header("origin", "https://evil.example")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/demo")
                .header("host", "127.0.0.1:8787")
                .header("x-sentinel-client", "dashboard")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
}
