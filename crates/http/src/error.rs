use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;

#[derive(Debug)]
pub struct HttpApiError(pub intuitionlab_api::ApiError);

pub type HttpResult<T> = Result<T, HttpApiError>;

impl From<intuitionlab_api::ApiError> for HttpApiError {
    fn from(value: intuitionlab_api::ApiError) -> Self {
        Self(value)
    }
}

impl From<intuitionlab_core::AppError> for HttpApiError {
    fn from(value: intuitionlab_core::AppError) -> Self {
        Self(value.into())
    }
}

impl IntoResponse for HttpApiError {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            intuitionlab_api::ApiError::Validation(_) => StatusCode::BAD_REQUEST,
            intuitionlab_api::ApiError::NotFound(_) => StatusCode::NOT_FOUND,
            intuitionlab_api::ApiError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let envelope = self.0.into_envelope();
        (status, Json(envelope)).into_response()
    }
}
