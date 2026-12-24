use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

const ID: &str = "/invoices/7f0c1f1e-3b1a-4c55-9d2e-0a6f5b8c9d10";

async fn status(method: &str, path: &str) -> StatusCode {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .body(Body::empty())
        .unwrap();
    billhound_api::router()
        .oneshot(request)
        .await
        .unwrap()
        .status()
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
            status(method, &path).await,
            StatusCode::NOT_IMPLEMENTED,
            "{method} {path}"
        );
    }
}

#[tokio::test]
async fn unknown_routes_answer_not_found() {
    assert_eq!(status("GET", "/other").await, StatusCode::NOT_FOUND);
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
