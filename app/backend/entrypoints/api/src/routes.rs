use axum::{
    Extension, Json,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::StatusCode,
};
use billhound_application::{
    correct_invoice::CorrectInvoice, create_invoice::CreateInvoice, decide_invoice::DecideInvoice,
    get_invoice::GetInvoice, list_invoices::ListInvoices,
};
use billhound_contracts::{
    CorrectionRequest, CreateInvoiceRequest, CreateInvoiceResponse, DecisionRequest, ErrorBody,
    InvoiceDetail, InvoiceList, InvoiceStatusDto,
};
use billhound_domain::InvoiceId;
use serde::Deserialize;
use uuid::Uuid;

use crate::{Analyst, AppState, convert, error::ApiError};

/// In characters. The contract says the same.
const MAX_FILE_NAME: usize = 200;
const MAX_NOTE: usize = 1000;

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
pub async fn create_invoice(
    State(state): State<AppState>,
    body: Result<Json<CreateInvoiceRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<CreateInvoiceResponse>), ApiError> {
    let Json(CreateInvoiceRequest { file_name }) = body?;
    if file_name.trim().is_empty() || file_name.chars().count() > MAX_FILE_NAME {
        return Err(ApiError::InvalidRequest);
    }
    let use_case = CreateInvoice {
        repository: state.repository,
        storage: state.storage,
    };
    let (id, upload_url) = use_case.run(file_name).await?;
    let id = id.0;
    Ok((
        StatusCode::CREATED,
        Json(CreateInvoiceResponse { id, upload_url }),
    ))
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
    detail(state, InvoiceId(id)).await
}

async fn detail(state: AppState, id: InvoiceId) -> Result<Json<InvoiceDetail>, ApiError> {
    let use_case = GetInvoice {
        repository: state.repository,
        storage: state.storage,
    };
    let (invoice, pdf_url) = use_case.run(id).await?;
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
pub async fn correct_invoice(
    State(state): State<AppState>,
    Extension(Analyst(analyst)): Extension<Analyst>,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<CorrectionRequest>, JsonRejection>,
) -> Result<Json<InvoiceDetail>, ApiError> {
    let id = InvoiceId(id?.0);
    let Json(CorrectionRequest { before, after }) = body?;
    let before = convert::domain_data(before).ok_or(ApiError::InvalidRequest)?;
    let after = convert::domain_data(after).ok_or(ApiError::InvalidRequest)?;
    let use_case = CorrectInvoice {
        repository: state.repository.clone(),
    };
    use_case.run(id, &before, &after, &analyst).await?;
    detail(state, id).await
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
pub async fn decide_invoice(
    State(state): State<AppState>,
    Extension(Analyst(analyst)): Extension<Analyst>,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<DecisionRequest>, JsonRejection>,
) -> Result<Json<InvoiceDetail>, ApiError> {
    let id = InvoiceId(id?.0);
    let Json(DecisionRequest {
        outcome,
        seen,
        note,
    }) = body?;
    let seen = convert::domain_data(seen).ok_or(ApiError::InvalidRequest)?;
    let note = note.filter(|note| !note.trim().is_empty());
    if note.as_ref().is_some_and(|n| n.chars().count() > MAX_NOTE) {
        return Err(ApiError::InvalidRequest);
    }
    let use_case = DecideInvoice {
        repository: state.repository.clone(),
    };
    use_case
        .run(id, &seen, convert::domain_outcome(outcome), note, analyst)
        .await?;
    detail(state, id).await
}
