use std::sync::Arc;

use axum::{
    body::{Body, to_bytes},
    http::Request,
    response::Response,
};
use billhound_api::AppState;
use billhound_fakes::{FakeRepository, FakeStorage};
use serde::de::DeserializeOwned;
use tower::ServiceExt;

/// Sends a request to a new API that has the sample invoices.
pub async fn send(method: &str, path: &str) -> Response {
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

pub async fn json<T: DeserializeOwned>(response: Response) -> T {
    let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}
