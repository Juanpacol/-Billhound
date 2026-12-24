mod common;

use axum::http::StatusCode;
use billhound_contracts::{
    DuplicateReasonDto, ErrorBody, ErrorCode, FailureReasonDto, FlagDto, InvoiceDetail,
    InvoiceList, InvoiceStatusDto, OutcomeDto,
};
use common::{json, send};
use uuid::Uuid;

// The sample invoices have fixed IDs.
const APPROVED: u128 = 1;
const DUPLICATE: u128 = 2;
const FAILED: u128 = 5;
const PENDING: u128 = 6;

async fn detail(id: u128) -> InvoiceDetail {
    let response = send("GET", &format!("/invoices/{}", Uuid::from_u128(id))).await;
    assert_eq!(response.status(), StatusCode::OK);
    json(response).await
}

async fn list(query: &str) -> InvoiceList {
    let response = send("GET", &format!("/invoices{query}")).await;
    assert_eq!(response.status(), StatusCode::OK);
    json(response).await
}

#[tokio::test]
async fn the_list_shows_every_invoice_newest_first() {
    let invoices = list("").await.invoices;
    assert_eq!(invoices.len(), 6);
    assert!(invoices.is_sorted_by(|a, b| a.created_at >= b.created_at));

    let approved = invoices.last().unwrap();
    assert_eq!(approved.id, Uuid::from_u128(APPROVED));
    assert_eq!(approved.supplier_name.as_deref(), Some("Papelería Ejemplo"));
    assert_eq!(approved.invoice_number.as_deref(), Some("F-101"));
    assert_eq!(approved.total.as_ref().unwrap().minor_units, 121_000);
}

#[tokio::test]
async fn the_list_can_show_one_status() {
    for (name, status, count) in [
        ("pending", InvoiceStatusDto::Pending, 1),
        ("in_review", InvoiceStatusDto::InReview, 2),
        ("failed", InvoiceStatusDto::Failed, 1),
        ("approved", InvoiceStatusDto::Approved, 1),
        ("rejected", InvoiceStatusDto::Rejected, 1),
    ] {
        let invoices = list(&format!("?status={name}")).await.invoices;
        assert_eq!(invoices.len(), count, "{name}");
        assert!(invoices.iter().all(|i| i.status == status), "{name}");
    }
}

#[tokio::test]
async fn a_reviewed_invoice_shows_its_data_and_decision() {
    let invoice = detail(APPROVED).await;
    let data = invoice.data.unwrap();
    assert_eq!(data.supplier_tax_id, "B-00000001");
    assert_eq!(data.total.currency, "EUR");
    assert!(data.bank_account.is_some());
    assert_eq!(invoice.decision.unwrap().outcome, OutcomeDto::Approved);
    assert!(invoice.pdf_url.is_some());
}

#[tokio::test]
async fn a_flag_explains_its_reason() {
    let flags = detail(DUPLICATE).await.flags;
    let expected = FlagDto::Duplicate {
        matching_invoice_id: Uuid::from_u128(APPROVED),
        reason: DuplicateReasonDto::SameNumber,
    };
    assert_eq!(flags, [expected]);
}

#[tokio::test]
async fn a_failed_invoice_shows_why_and_keeps_its_pdf() {
    let invoice = detail(FAILED).await;
    assert_eq!(invoice.failure, Some(FailureReasonDto::Unreadable));
    assert!(invoice.pdf_url.is_some());
}

#[tokio::test]
async fn a_pending_invoice_has_no_pdf_link() {
    let invoice = detail(PENDING).await;
    assert_eq!(invoice.status, InvoiceStatusDto::Pending);
    assert_eq!(invoice.pdf_url, None);
}

#[tokio::test]
async fn an_unknown_invoice_is_not_found() {
    let response = send("GET", &format!("/invoices/{}", Uuid::from_u128(99))).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(json::<ErrorBody>(response).await.code, ErrorCode::NotFound);
}

#[tokio::test]
async fn a_wrong_id_or_status_is_an_invalid_request() {
    for path in ["/invoices/abc", "/invoices?status=paid"] {
        let response = send("GET", path).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path}");
        let body: ErrorBody = json(response).await;
        assert_eq!(body.code, ErrorCode::InvalidRequest, "{path}");
    }
}
