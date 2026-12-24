use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
};
use billhound_application::{get_invoice::GetInvoice, list_invoices::ListInvoices};
use billhound_contracts::{
    CorrectionRequest, CreateInvoiceRequest, CreateInvoiceResponse, DecisionRequest, ErrorBody,
    InvoiceDetail, InvoiceList, InvoiceStatusDto,
};
use billhound_domain::InvoiceId;
use serde::Deserialize;
use uuid::Uuid;

use crate::{AppState, convert, error::ApiError};

#[derive(Deserialize)]
pub struct ListQuery {
    status: Option<InvoiceStatusDto>,
}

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
pub async fn list_invoices(
    State(state): State<AppState>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Result<Json<InvoiceList>, ApiError> {
    let Query(query) = query?;
    let use_case = ListInvoices {
        repository: state.repository,
    };
    let invoices = use_case
        .run(query.status.map(convert::domain_status))
        .await?;
    Ok(Json(InvoiceList {
        invoices: invoices.into_iter().map(convert::summary).collect(),
    }))
}

/// Returns one invoice with all its details.
#[utoipa::path(
    get,
    path = "/invoices/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = InvoiceDetail),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn get_invoice(
    State(state): State<AppState>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<InvoiceDetail>, ApiError> {
    let Path(id) = id?;
    let use_case = GetInvoice {
        repository: state.repository,
        storage: state.storage,
    };
    let (invoice, pdf_url) = use_case.run(InvoiceId(id)).await?;
    Ok(Json(convert::detail(invoice, pdf_url)))
}

/// Corrects fields the model misread and checks for fraud again.
#[utoipa::path(
    post,
    path = "/invoices/{id}/corrections",
    params(("id" = Uuid, Path)),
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
    params(("id" = Uuid, Path)),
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
