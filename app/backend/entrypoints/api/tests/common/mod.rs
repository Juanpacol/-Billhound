// Each test file uses only some of these.
#![allow(dead_code)]

use std::sync::Arc;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, header::CONTENT_TYPE},
    response::Response,
};
use billhound_api::{AppState, Login};
use billhound_fakes::{FakeRepository, FakeStorage};
use serde::de::DeserializeOwned;
use tower::ServiceExt;

/// A new API that has the sample invoices.
pub fn app() -> Router {
    app_with(Login::Local)
}

pub fn app_with(login: Login) -> Router {
    let state = AppState {
        repository: Arc::new(FakeRepository::with_samples()),
        storage: Arc::new(FakeStorage::default()),
    };
    billhound_api::router(state, login)
}

pub async fn send_to(app: &Router, method: &str, path: &str, body: &str) -> Response {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    app.clone().oneshot(request).await.unwrap()
}

/// Sends one request without a body to a new API.
pub async fn send(method: &str, path: &str) -> Response {
    send_to(&app(), method, path, "").await
}

pub async fn json<T: DeserializeOwned>(response: Response) -> T {
    let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}
