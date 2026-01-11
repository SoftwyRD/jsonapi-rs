use axum::{
    body::Body,
    response::{IntoResponse, Response},
};
use http::{header, HeaderValue, StatusCode};
use jsonapi_core::types::document::Document;
use serde::Serialize;

// The official JSON:API media type
const JSON_API_MEDIA_TYPE: &str = "application/vnd.api+json";

/// A Wrapper around the Core Document to enable Axum integration.
/// This exists to satisfy Rust's Orphan Rules.
#[derive(Serialize)]
pub struct JsonApiResponse<T>(pub Document<T>);

impl<T> IntoResponse for JsonApiResponse<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        // Serialize the document
        let body = match serde_json::to_vec(&self) {
            Ok(bytes) => Body::from(bytes),
            Err(err) => {
                // Fallback for serialization failure (should be rare)
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to serialize JSON:API response: {}", err),
                )
                    .into_response();
            }
        };

        // Determine status code:
        // - If errors are present, 400 is a safe default (user should override if needed)
        // - If data is present, 200 OK.
        let status = if self.0.errors.is_some() {
            // Note: In a real app, you might want to inspect the error status code
            StatusCode::BAD_REQUEST
        } else {
            StatusCode::OK
        };

        Response::builder()
            .status(status)
            .header(
                header::CONTENT_TYPE,
                HeaderValue::from_static(JSON_API_MEDIA_TYPE),
            )
            .body(body)
            .unwrap()
    }
}
