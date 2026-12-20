//! One error type for every HTTP response that is not a success.
//!
//! Handlers return `Result<T, ApiError>` and use `?`; Axum turns the error into
//! a JSON response through `IntoResponse` (the role of a `@ControllerAdvice`).

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Debug)]
pub enum ApiError {
    NotFound,
    Validation(String),
    Unauthorized,
    Forbidden,
    Conflict(String),
    /// Unexpected failure. The details are logged, never sent to the client:
    /// they may contain personal data or internals.
    Internal(anyhow::Error),
}

/// Body: `{"error": {"code": "conflict", "message": "..."}}`.
///
/// `code` is stable and is what the frontend translates (Swedish/Spanish).
/// `message` is a technical hint in English, for debugging only.
#[derive(Serialize)]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(Serialize)]
struct ErrorDetail {
    code: &'static str,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            ApiError::NotFound => (
                StatusCode::NOT_FOUND,
                "not_found",
                "resource not found".to_string(),
            ),
            ApiError::Validation(message) => (StatusCode::BAD_REQUEST, "validation", message),
            ApiError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "authentication required".to_string(),
            ),
            ApiError::Forbidden => (
                StatusCode::FORBIDDEN,
                "forbidden",
                "not allowed".to_string(),
            ),
            ApiError::Conflict(message) => (StatusCode::CONFLICT, "conflict", message),
            ApiError::Internal(error) => {
                // `{:#}` prints the whole chain of causes on one line.
                tracing::error!("internal error: {error:#}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "internal error".to_string(),
                )
            }
        };

        let body = ErrorBody {
            error: ErrorDetail { code, message },
        };
        (status, Json(body)).into_response()
    }
}

// `From` impls let `?` convert other error types into `ApiError` automatically.

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        ApiError::Internal(error)
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        match error {
            sqlx::Error::RowNotFound => ApiError::NotFound,
            other => ApiError::Internal(other.into()),
        }
    }
}
