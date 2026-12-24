//! HTTP API. Block 3 fills in the routes.

mod convert;
mod error;
mod login;
mod routes;

use std::sync::Arc;

use axum::{Router, middleware::from_fn_with_state};
use billhound_application::{
    AppError,
    ports::{InvoiceRepository, InvoiceStorage},
};
use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};

use error::ApiError;
pub use login::{Analyst, Login};

/// What the routes need. Every request shares the same one.
#[derive(Clone)]
pub struct AppState {
    pub repository: Arc<dyn InvoiceRepository>,
    pub storage: Arc<dyn InvoiceStorage>,
}

#[derive(OpenApi)]
#[openapi(info(
    title = "Billhound API",
    description = "Upload supplier invoices, review their flags and decide.",
    version = "1"
))]
struct ApiDoc;

fn api() -> OpenApiRouter<AppState> {
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(routes::create_invoice, routes::list_invoices))
        .routes(routes!(routes::get_invoice))
        .routes(routes!(routes::correct_invoice))
        .routes(routes!(routes::decide_invoice))
}

pub fn router(state: AppState, login: Login) -> Router {
    let router: Router<AppState> = api().into();
    router
        .fallback(async || ApiError::App(AppError::NotFound))
        .layer(from_fn_with_state(login, login::identify))
        .with_state(state)
}

/// The text of contracts/openapi.json.
pub fn openapi_json() -> String {
    let mut document = api().into_openapi();
    // Without this, the file has a license with an empty name.
    document.info.license = None;
    let mut json = document
        .to_pretty_json()
        .expect("the OpenAPI document is always valid JSON");
    json.push('\n');
    json
}
