mod common;

use axum::http::StatusCode;
use billhound_contracts::{
    CreateInvoiceResponse, ErrorBody, ErrorCode, InvoiceDetail, InvoiceStatusDto,
};
use common::{app, json, send_to};

fn body(file_name: &str) -> String {
    serde_json::json!({ "file_name": file_name }).to_string()
}

#[tokio::test]
async fn a_new_invoice_waits_for_its_pdf() {
    let app = app();
    let response = send_to(&app, "POST", "/invoices", &body("Factura ñ.pdf")).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let created: CreateInvoiceResponse = json(response).await;
    assert!(created.upload_url.contains(&created.id.to_string()));

    let response = send_to(&app, "GET", &format!("/invoices/{}", created.id), "").await;
    let invoice: InvoiceDetail = json(response).await;
    assert_eq!(invoice.status, InvoiceStatusDto::Pending);
    assert_eq!(invoice.file_name, "Factura ñ.pdf");
}

#[tokio::test]
async fn a_file_name_can_have_200_characters() {
    // Characters, not bytes: each ñ takes two bytes.
    let response = send_to(&app(), "POST", "/invoices", &body(&"ñ".repeat(200))).await;
    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn a_wrong_body_is_an_invalid_request() {
    for body in [
        body(""),
        body("   "),
        body(&"a".repeat(201)),
        "{}".to_string(),
        "not json".to_string(),
        r#"{"file_name":"a.pdf","id":"1"}"#.to_string(),
    ] {
        let response = send_to(&app(), "POST", "/invoices", &body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
        let error: ErrorBody = json(response).await;
        assert_eq!(error.code, ErrorCode::InvalidRequest, "{body}");
    }
}
