use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use billhound_application::AppError;
use billhound_contracts::{ErrorBody, ErrorCode};

/// The only place that turns an application error into an HTTP answer.
#[derive(Debug)]
pub struct ApiError(pub AppError);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = match &self.0 {
            AppError::NotFound => (StatusCode::NOT_FOUND, ErrorCode::NotFound),
            AppError::WrongStatus => (StatusCode::CONFLICT, ErrorCode::WrongStatus),
            AppError::Conflict => (StatusCode::CONFLICT, ErrorCode::Conflict),
            // The API never reads a PDF, so Unreadable is unexpected here.
            AppError::Unavailable(_) | AppError::Unreadable => {
                // The detail stays in the logs.
                tracing::error!(error = %self.0, "request failed");
                (StatusCode::SERVICE_UNAVAILABLE, ErrorCode::Unavailable)
            }
        };
        (status, Json(ErrorBody { code })).into_response()
    }
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;

    use super::*;

    #[tokio::test]
    async fn every_error_has_a_status_and_a_code() {
        let detail = "password of the database".to_string();
        for (error, status, code) in [
            (AppError::NotFound, 404, "not_found"),
            (AppError::WrongStatus, 409, "wrong_status"),
            (AppError::Conflict, 409, "conflict"),
            (AppError::Unreadable, 503, "unavailable"),
            (AppError::Unavailable(detail), 503, "unavailable"),
        ] {
            let response = ApiError(error).into_response();
            assert_eq!(response.status(), status);

            // The whole body, so no detail can slip in.
            let body = to_bytes(response.into_body(), 1024).await.unwrap();
            assert_eq!(body, format!(r#"{{"code":"{code}"}}"#));
        }
    }
}
