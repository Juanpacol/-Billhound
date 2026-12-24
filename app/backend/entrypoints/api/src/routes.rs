use axum::http::StatusCode;
use billhound_contracts::{
    CorrectionRequest, CreateInvoiceRequest, CreateInvoiceResponse, DecisionRequest, ErrorBody,
    InvoiceDetail, InvoiceList, InvoiceStatusDto,
};

/// Creates an invoice and returns the link to upload its PDF.
#[utoipa::path(
    post,
    path = "/invoices",
    request_body = CreateInvoiceRequest,
    responses(
        (status = 201, body = CreateInvoiceResponse),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn create_invoice() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}

/// Returns the newest 100 invoices.
#[utoipa::path(
    get,
    path = "/invoices",
    params(("status" = Option<InvoiceStatusDto>, Query, description = "Only this status")),
    responses(
        (status = 200, body = InvoiceList),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn list_invoices() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}

/// Returns one invoice with all its details.
#[utoipa::path(
    get,
    path = "/invoices/{id}",
    params(("id" = uuid::Uuid, Path)),
    responses(
        (status = 200, body = InvoiceDetail),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn get_invoice() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}

/// Corrects fields the model misread and checks for fraud again.
#[utoipa::path(
    post,
    path = "/invoices/{id}/corrections",
    params(("id" = uuid::Uuid, Path)),
    request_body = CorrectionRequest,
    responses(
        (status = 200, body = InvoiceDetail),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn correct_invoice() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}

/// Records the final decision of the analyst.
#[utoipa::path(
    post,
    path = "/invoices/{id}/decision",
    params(("id" = uuid::Uuid, Path)),
    request_body = DecisionRequest,
    responses(
        (status = 200, body = InvoiceDetail),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn decide_invoice() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}
