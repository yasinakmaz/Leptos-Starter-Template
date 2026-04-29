#[cfg(feature = "ssr")]
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("not found")]
    NotFound,
    #[error("unauthorized")]
    Unauthorized,
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("service unavailable")]
    ServiceUnavailable,
    #[error("internal server error")]
    Internal(String),
}

#[cfg(feature = "ssr")]
#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

#[cfg(feature = "ssr")]
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self {
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ApiError::ServiceUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            ApiError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, Json(ErrorBody { error: self.to_string() })).into_response()
    }
}

#[cfg(feature = "ssr")]
impl From<application::errors::AppError> for ApiError {
    fn from(err: application::errors::AppError) -> Self {
        use application::errors::AppError;
        match err {
            AppError::Domain(domain::errors::DomainError::NotFound(_)) => ApiError::NotFound,
            AppError::Domain(domain::errors::DomainError::Unauthorized) | AppError::Unauthorized => {
                ApiError::Unauthorized
            }
            AppError::Domain(domain::errors::DomainError::Validation(msg)) => {
                ApiError::BadRequest(msg)
            }
            AppError::Gateway(_) => ApiError::ServiceUnavailable,
            _ => ApiError::Internal(err.to_string()),
        }
    }
}
