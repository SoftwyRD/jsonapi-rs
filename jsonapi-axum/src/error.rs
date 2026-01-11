use crate::response::JsonApiResponse;
use axum::response::{IntoResponse, Response};
use http::StatusCode;
use jsonapi_core::{builders::JsonApiResponse as Builder, types::error::JsonApiError};

#[derive(Debug, thiserror::Error)]
pub enum AxumJsonApiError {
    #[error("Unsupported Media Type. Expected 'application/vnd.api+json'")]
    UnsupportedMediaType,

    #[error("Not Acceptable. Accept header contains invalid parameters.")]
    NotAcceptable,

    #[error("Invalid JSON: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Bad Request: {0}")]
    BadRequest(String),

    #[error("Internal Server Error")]
    InternalError,
}

impl IntoResponse for AxumJsonApiError {
    fn into_response(self) -> Response {
        let (status, title, detail) = match &self {
            Self::UnsupportedMediaType => (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "Unsupported Media Type",
                self.to_string(),
            ),
            Self::NotAcceptable => (
                StatusCode::NOT_ACCEPTABLE,
                "Not Acceptable",
                self.to_string(),
            ),
            Self::JsonError(e) => (StatusCode::BAD_REQUEST, "Invalid JSON", e.to_string()),
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, "Bad Request", msg.clone()),
            Self::InternalError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Error",
                "An unexpected error occurred.".to_string(),
            ),
        };

        let api_error = JsonApiError {
            status: Some(status.as_u16().to_string()),
            title: Some(title.to_string()),
            detail: Some(detail),
            ..Default::default()
        };

        let doc = Builder::err(vec![api_error]).build();

        // Return the document using the implementation we just wrote in response.rs
        (status, JsonApiResponse(doc)).into_response()
    }
}
