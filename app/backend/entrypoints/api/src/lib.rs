//! HTTP API. Block 3 fills in the routes.

mod routes;

use axum::Router;
use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};

#[derive(OpenApi)]
#[openapi(info(
    title = "Billhound API",
    description = "Upload supplier invoices, review their flags and decide.",
    version = "1"
))]
struct ApiDoc;

fn api() -> OpenApiRouter {
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(routes::create_invoice, routes::list_invoices))
        .routes(routes!(routes::get_invoice))
        .routes(routes!(routes::correct_invoice))
        .routes(routes!(routes::decide_invoice))
}

pub fn router() -> Router {
    api().into()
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
