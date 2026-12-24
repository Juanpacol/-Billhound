mod common;

use axum::http::StatusCode;
use billhound_contracts::{ErrorBody, ErrorCode};
use common::{json, send};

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
