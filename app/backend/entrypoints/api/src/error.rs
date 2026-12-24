use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use billhound_application::AppError;
use billhound_contracts::{ErrorBody, ErrorCode};

/// The only place that turns an error into an HTTP answer.
#[derive(Debug)]
pub enum ApiError {
    /// The request does not follow the contract.
    InvalidRequest,
    /// Nobody is logged in.
    Unauthorized,
    App(AppError),
}

impl From<AppError> for ApiError {
    fn from(error: AppError) -> Self {
        Self::App(error)
    }
}

impl From<JsonRejection> for ApiError {
    fn from(_: JsonRejection) -> Self {
        Self::InvalidRequest
    }
}

impl From<PathRejection> for ApiError {
    fn from(_: PathRejection) -> Self {
        Self::InvalidRequest
    }
}

impl From<QueryRejection> for ApiError {
    fn from(_: QueryRejection) -> Self {
        Self::InvalidRequest
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let error = match self {
            Self::InvalidRequest => {
                return answer(StatusCode::BAD_REQUEST, ErrorCode::InvalidRequest);
            }
            Self::Unauthorized => {
                return answer(StatusCode::UNAUTHORIZED, ErrorCode::Unauthorized);
            }
            Self::App(error) => error,
        };
        let (status, code) = match &error {
            AppError::NotFound => (StatusCode::NOT_FOUND, ErrorCode::NotFound),
            AppError::WrongStatus => (StatusCode::CONFLICT, ErrorCode::WrongStatus),
            AppError::Conflict => (StatusCode::CONFLICT, ErrorCode::Conflict),
            // The API never reads a PDF, so Unreadable is unexpected here.
            AppError::Unavailable(_) | AppError::Unreadable => {
                // The detail stays in the logs.
                tracing::error!(%error, "request failed");
                (StatusCode::SERVICE_UNAVAILABLE, ErrorCode::Unavailable)
            }
        };
        answer(status, code)
    }
}

fn answer(status: StatusCode, code: ErrorCode) -> Response {
    (status, Json(ErrorBody { code })).into_response()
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
            let response = ApiError::App(error).into_response();
            assert_eq!(response.status(), status);

            // The whole body, so no detail can slip in.
            let body = to_bytes(response.into_body(), 1024).await.unwrap();
            assert_eq!(body, format!(r#"{{"code":"{code}"}}"#));
        }
    }
}
