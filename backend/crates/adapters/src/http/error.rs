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

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `into_response` and returns the status and the parsed JSON body.
    async fn render(error: ApiError) -> (StatusCode, serde_json::Value) {
        let response = error.into_response();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn maps_each_variant_to_status_and_code() {
        let cases = [
            (ApiError::NotFound, StatusCode::NOT_FOUND, "not_found"),
            (
                ApiError::Validation("bad".into()),
                StatusCode::BAD_REQUEST,
                "validation",
            ),
            (
                ApiError::Unauthorized,
                StatusCode::UNAUTHORIZED,
                "unauthorized",
            ),
            (ApiError::Forbidden, StatusCode::FORBIDDEN, "forbidden"),
            (
                ApiError::Conflict("full".into()),
                StatusCode::CONFLICT,
                "conflict",
            ),
        ];

        for (error, expected_status, expected_code) in cases {
            let (status, body) = render(error).await;
            assert_eq!(status, expected_status);
            assert_eq!(body["error"]["code"], expected_code);
        }
    }

    #[tokio::test]
    async fn keeps_the_message_of_client_errors() {
        let (_, body) = render(ApiError::Conflict("no seats left".into())).await;

        assert_eq!(body["error"]["message"], "no seats left");
    }

    #[tokio::test]
    async fn internal_error_does_not_leak_details() {
        let secret = "patient 19900101-1234 not found in table x";
        let (status, body) = render(ApiError::Internal(anyhow::anyhow!(secret))).await;

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["error"]["code"], "internal");
        assert!(!body.to_string().contains("19900101"));
    }

    #[test]
    fn row_not_found_becomes_not_found() {
        assert!(matches!(
            ApiError::from(sqlx::Error::RowNotFound),
            ApiError::NotFound
        ));
    }
}
