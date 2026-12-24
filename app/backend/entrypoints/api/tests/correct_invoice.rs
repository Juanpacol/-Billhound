mod common;

use axum::{Router, http::StatusCode, response::Response};
use billhound_contracts::{
    CorrectionRequest, DuplicateReasonDto, ErrorBody, ErrorCode, FlagDto, InvoiceDataDto,
    InvoiceDetail, InvoiceStatusDto,
};
use common::{app, json, send_to};
use uuid::Uuid;

// The sample invoices have fixed IDs.
const APPROVED: u128 = 1;
const DUPLICATE: u128 = 2;
const NEW_ACCOUNT: u128 = 3;
const REJECTED: u128 = 4;
const FAILED: u128 = 5;
const PENDING: u128 = 6;

async fn detail(app: &Router, id: u128) -> InvoiceDetail {
    let path = format!("/invoices/{}", Uuid::from_u128(id));
    json(send_to(app, "GET", &path, "").await).await
}

async fn data(app: &Router, id: u128) -> InvoiceDataDto {
    detail(app, id).await.data.unwrap()
}

async fn correct(
    app: &Router,
    id: u128,
    before: &InvoiceDataDto,
    after: &InvoiceDataDto,
) -> Response {
    let path = format!("/invoices/{}/corrections", Uuid::from_u128(id));
    let request = CorrectionRequest {
        before: before.clone(),
        after: after.clone(),
    };
    let body = serde_json::to_string(&request).unwrap();
    send_to(app, "POST", &path, &body).await
}

async fn assert_error(response: Response, status: StatusCode, code: ErrorCode) {
    assert_eq!(response.status(), status);
    assert_eq!(json::<ErrorBody>(response).await.code, code);
}

#[tokio::test]
async fn correcting_the_account_removes_its_flag() {
    let app = app();
    let before = data(&app, NEW_ACCOUNT).await;
    let mut after = before.clone();
    after.bank_account = data(&app, APPROVED).await.bank_account;

    let response = correct(&app, NEW_ACCOUNT, &before, &after).await;
    assert_eq!(response.status(), StatusCode::OK);
    let invoice: InvoiceDetail = json(response).await;
    assert_eq!(invoice.status, InvoiceStatusDto::InReview);
    assert_eq!(invoice.data, Some(after.clone()));
    assert_eq!(invoice.flags, []);

    let [correction] = &invoice.corrections[..] else {
        panic!("one correction expected");
    };
    assert_eq!(correction.before, before);
    assert_eq!(correction.after, after);
    assert_eq!(correction.analyst, "local-analyst");
}

#[tokio::test]
async fn the_rules_run_again_with_the_new_values() {
    let app = app();
    let before = data(&app, DUPLICATE).await;
    let mut after = before.clone();
    after.invoice_number = "F-103".into();

    // The number is new, but the amount and the date still match.
    let response = correct(&app, DUPLICATE, &before, &after).await;
    let expected = FlagDto::Duplicate {
        matching_invoice_id: Uuid::from_u128(APPROVED),
        reason: DuplicateReasonDto::SameAmountAndDate,
    };
    assert_eq!(json::<InvoiceDetail>(response).await.flags, [expected]);
}

#[tokio::test]
async fn an_old_view_of_the_invoice_is_a_conflict() {
    let app = app();
    let before = data(&app, DUPLICATE).await;
    let mut after = before.clone();
    after.total.minor_units = 5;
    correct(&app, DUPLICATE, &before, &after).await;

    let again = correct(&app, DUPLICATE, &before, &after).await;
    assert_error(again, StatusCode::CONFLICT, ErrorCode::Conflict).await;
    assert_eq!(detail(&app, DUPLICATE).await.corrections.len(), 1);
}

#[tokio::test]
async fn only_an_invoice_in_review_accepts_a_correction() {
    let app = app();
    let any = data(&app, DUPLICATE).await;
    for id in [APPROVED, REJECTED, FAILED, PENDING] {
        let response = correct(&app, id, &any, &any).await;
        assert_error(response, StatusCode::CONFLICT, ErrorCode::WrongStatus).await;
    }
    let response = correct(&app, 99, &any, &any).await;
    assert_error(response, StatusCode::NOT_FOUND, ErrorCode::NotFound).await;
}

#[tokio::test]
async fn a_wrong_value_is_an_invalid_request() {
    let app = app();
    let before = data(&app, DUPLICATE).await;
    let changes: [fn(&mut InvoiceDataDto); 8] = [
        |data| data.supplier_name = " ".into(),
        |data| data.supplier_tax_id = "-".into(),
        |data| data.invoice_number = String::new(),
        |data| data.total.currency = "EURO".into(),
        |data| data.total.minor_units = 0,
        |data| data.total.minor_units = -5,
        |data| data.total.minor_units = -100,
        |data| data.total.minor_units = i64::MIN,
    ];
    for (index, change) in changes.into_iter().enumerate() {
        let mut after = before.clone();
        change(&mut after);
        let response = correct(&app, DUPLICATE, &before, &after).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "change {index}");
        let error: ErrorBody = json(response).await;
        assert_eq!(error.code, ErrorCode::InvalidRequest);
    }
    assert!(detail(&app, DUPLICATE).await.corrections.is_empty());
}
