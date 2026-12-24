use std::sync::Arc;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    response::Response,
};
use billhound_api::AppState;
use billhound_contracts::{ErrorBody, ErrorCode};
use billhound_fakes::{FakeRepository, FakeStorage};
use tower::ServiceExt;

const ID: &str = "/invoices/7f0c1f1e-3b1a-4c55-9d2e-0a6f5b8c9d10";

async fn send(method: &str, path: &str) -> Response {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .body(Body::empty())
        .unwrap();
    let state = AppState {
        repository: Arc::new(FakeRepository::with_samples()),
        storage: Arc::new(FakeStorage::default()),
    };
    billhound_api::router(state).oneshot(request).await.unwrap()
}

#[tokio::test]
async fn the_five_routes_answer_not_implemented() {
    for (method, path) in [
        ("POST", "/invoices".to_string()),
        ("GET", "/invoices".to_string()),
        ("GET", ID.to_string()),
        ("POST", format!("{ID}/corrections")),
        ("POST", format!("{ID}/decision")),
    ] {
        assert_eq!(
            send(method, &path).await.status(),
            StatusCode::NOT_IMPLEMENTED,
            "{method} {path}"
        );
    }
}

#[tokio::test]
async fn unknown_routes_answer_not_found() {
    let response = send("GET", "/other").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let body = to_bytes(response.into_body(), 1024).await.unwrap();
    let body: ErrorBody = serde_json::from_slice(&body).unwrap();
    assert_eq!(body.code, ErrorCode::NotFound);
}

#[test]
fn openapi_file_matches_the_code() {
    let file = include_str!("../../../contracts/openapi.json");
    assert!(
        file == billhound_api::openapi_json(),
        "contracts/openapi.json is out of date. Run: \
         cargo run -p billhound-api --bin openapi > contracts/openapi.json"
    );
}
