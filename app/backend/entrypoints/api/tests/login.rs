mod common;

use axum::http::StatusCode;
use billhound_api::Login;
use billhound_contracts::{ErrorBody, ErrorCode};
use common::{app_with, json, send_to};

#[tokio::test]
async fn every_route_needs_a_login() {
    let app = app_with(Login::ApiGateway);
    let id = "/invoices/00000000-0000-0000-0000-000000000001";
    for (method, path) in [
        ("POST", "/invoices".to_string()),
        ("GET", "/invoices".to_string()),
        ("GET", id.to_string()),
        ("POST", format!("{id}/corrections")),
        ("POST", format!("{id}/decision")),
        ("GET", "/other".to_string()),
    ] {
        let response = send_to(&app, method, &path, "").await;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "{method} {path}"
        );
        let error: ErrorBody = json(response).await;
        assert_eq!(error.code, ErrorCode::Unauthorized);
    }
}
