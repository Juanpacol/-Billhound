mod common;

use axum::http::StatusCode;
use billhound_contracts::{ErrorBody, ErrorCode};
use common::{json, send};

const ID: &str = "/invoices/7f0c1f1e-3b1a-4c55-9d2e-0a6f5b8c9d10";

#[tokio::test]
async fn unfinished_routes_answer_not_implemented() {
    for (method, path) in [
        ("POST", "/invoices".to_string()),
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
    assert_eq!(json::<ErrorBody>(response).await.code, ErrorCode::NotFound);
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
