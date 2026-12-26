mod common;

use axum::{Router, http::StatusCode, response::Response};
use billhound_contracts::{
    CorrectionRequest, ErrorBody, ErrorCode, InvoiceDataDto, InvoiceDetail, InvoiceList,
    InvoiceStatusDto, OutcomeDto,
};
use common::{app, json, send_to};
use serde_json::json as body;
use uuid::Uuid;

// The sample invoices have fixed IDs.
const APPROVED: u128 = 1;
const IN_REVIEW: u128 = 2;
const REJECTED: u128 = 4;
const FAILED: u128 = 5;
const PENDING: u128 = 6;

async fn data(app: &Router, id: u128) -> Option<InvoiceDataDto> {
    let path = format!("/invoices/{}", Uuid::from_u128(id));
    let invoice: InvoiceDetail = json(send_to(app, "GET", &path, "").await).await;
    invoice.data
}

/// Adds the current data to the body, as if the analyst had just opened the
/// invoice. An invoice without data uses the data of another one.
async fn decide(app: &Router, id: u128, mut body: serde_json::Value) -> Response {
    let seen = match data(app, id).await {
        Some(data) => data,
        None => data(app, IN_REVIEW).await.unwrap(),
    };
    body["seen"] = body!(seen);
    send_decision(app, id, body).await
}

async fn send_decision(app: &Router, id: u128, body: serde_json::Value) -> Response {
    let path = format!("/invoices/{}/decision", Uuid::from_u128(id));
    send_to(app, "POST", &path, &body.to_string()).await
}

async fn assert_error(response: Response, status: StatusCode, code: ErrorCode) {
    assert_eq!(response.status(), status);
    assert_eq!(json::<ErrorBody>(response).await.code, code);
}

#[tokio::test]
async fn a_decision_records_who_when_and_why() {
    for (outcome, expected, status) in [
        ("approved", OutcomeDto::Approved, InvoiceStatusDto::Approved),
        ("rejected", OutcomeDto::Rejected, InvoiceStatusDto::Rejected),
    ] {
        let app = app();
        let request = body!({ "outcome": outcome, "note": "Checked by phone" });
        let response = decide(&app, IN_REVIEW, request).await;
        assert_eq!(response.status(), StatusCode::OK);

        let invoice: InvoiceDetail = json(response).await;
        assert_eq!(invoice.status, status);
        assert_eq!(invoice.flags.len(), 1, "the flags stay");
        let decision = invoice.decision.unwrap();
        assert_eq!(decision.outcome, expected);
        assert_eq!(decision.analyst, "local-analyst");
        assert_eq!(decision.note.as_deref(), Some("Checked by phone"));
        assert!(decision.decided_at > invoice.created_at);

        let response = send_to(&app, "GET", "/invoices?status=in_review", "").await;
        assert_eq!(json::<InvoiceList>(response).await.invoices.len(), 1);
    }
}

#[tokio::test]
async fn a_second_decision_changes_nothing() {
    let app = app();
    decide(&app, IN_REVIEW, body!({ "outcome": "approved" })).await;

    for outcome in ["approved", "rejected"] {
        let again = decide(&app, IN_REVIEW, body!({ "outcome": outcome })).await;
        assert_error(again, StatusCode::CONFLICT, ErrorCode::WrongStatus).await;
    }

    let path = format!("/invoices/{}", Uuid::from_u128(IN_REVIEW));
    let invoice: InvoiceDetail = json(send_to(&app, "GET", &path, "").await).await;
    assert_eq!(invoice.status, InvoiceStatusDto::Approved);
}

#[tokio::test]
async fn a_decision_on_outdated_data_saves_nothing() {
    let app = app();
    let seen = data(&app, IN_REVIEW).await.unwrap();
    let mut corrected = seen.clone();
    corrected.total.minor_units = 99_900;
    let correction = CorrectionRequest {
        before: seen.clone(),
        after: corrected.clone(),
    };
    let path = format!("/invoices/{}", Uuid::from_u128(IN_REVIEW));
    let corrections = format!("{path}/corrections");
    let response = send_to(&app, "POST", &corrections, &body!(correction).to_string()).await;
    assert_eq!(response.status(), StatusCode::OK);

    for outcome in ["approved", "rejected"] {
        let request = body!({ "outcome": outcome, "seen": seen });
        let response = send_decision(&app, IN_REVIEW, request).await;
        assert_error(response, StatusCode::CONFLICT, ErrorCode::Conflict).await;
    }
    let invoice: InvoiceDetail = json(send_to(&app, "GET", &path, "").await).await;
    assert_eq!(invoice.status, InvoiceStatusDto::InReview);
    assert_eq!(invoice.decision, None);

    let request = body!({ "outcome": "approved", "seen": corrected });
    let response = send_decision(&app, IN_REVIEW, request).await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_decision_must_say_which_data_the_analyst_saw() {
    let app = app();
    let mut wrong = data(&app, IN_REVIEW).await.unwrap();
    wrong.total.currency = "euros".into();
    for request in [
        body!({ "outcome": "approved" }),
        body!({ "outcome": "approved", "seen": null }),
        body!({ "outcome": "approved", "seen": wrong }),
    ] {
        let response = send_decision(&app, IN_REVIEW, request).await;
        assert_error(response, StatusCode::BAD_REQUEST, ErrorCode::InvalidRequest).await;
    }
}

#[tokio::test]
async fn only_an_invoice_in_review_accepts_a_decision() {
    for id in [APPROVED, REJECTED, FAILED, PENDING] {
        let response = decide(&app(), id, body!({ "outcome": "approved" })).await;
        assert_error(response, StatusCode::CONFLICT, ErrorCode::WrongStatus).await;
    }
}

#[tokio::test]
async fn an_unknown_invoice_is_not_found() {
    let app = app();
    let seen = data(&app, IN_REVIEW).await.unwrap();
    let request = body!({ "outcome": "approved", "seen": seen });
    let response = send_decision(&app, 99, request).await;
    assert_error(response, StatusCode::NOT_FOUND, ErrorCode::NotFound).await;
}

#[tokio::test]
async fn an_empty_note_counts_as_no_note() {
    let request = body!({ "outcome": "approved", "note": "  " });
    let invoice: InvoiceDetail = json(decide(&app(), IN_REVIEW, request).await).await;
    assert_eq!(invoice.decision.unwrap().note, None);
}

#[tokio::test]
async fn a_note_can_have_1000_characters() {
    let request = body!({ "outcome": "approved", "note": "ñ".repeat(1000) });
    let response = decide(&app(), IN_REVIEW, request).await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_wrong_body_is_an_invalid_request() {
    for request in [
        body!({}),
        body!({ "outcome": "paid" }),
        body!({ "outcome": "approved", "note": "a".repeat(1001) }),
        // The name comes from the login, so the body cannot send one.
        body!({ "outcome": "approved", "analyst": "ana" }),
    ] {
        let response = decide(&app(), IN_REVIEW, request).await;
        assert_error(response, StatusCode::BAD_REQUEST, ErrorCode::InvalidRequest).await;
    }
}
