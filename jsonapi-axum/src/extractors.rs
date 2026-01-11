use crate::error::AxumJsonApiError;
use axum::{
    async_trait,
    body::Bytes,
    extract::FromRequest,
    http::{header, Request},
};
use jsonapi_core::types::{
    document::{Document, PrimaryData, Resources},
    resource::{ResourceIdentifier, ResourceLinkage, ResourceObject},
};
use serde::de::DeserializeOwned;

const JSON_API_MEDIA_TYPE: &str = "application/vnd.api+json";

// ------------------------------------------------------------------------
// 1. Generic Request Extractor
// Parses ANY valid JSON:API Document (Collection, Single, or Linkage)
// ------------------------------------------------------------------------
pub struct JsonApiRequest<T>(pub Document<T>);

#[async_trait]
impl<S, T> FromRequest<S> for JsonApiRequest<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = AxumJsonApiError;

    async fn from_request(
        req: Request<axum::body::Body>,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        // 1. Validate Content-Type
        if let Some(content_type) = req.headers().get(header::CONTENT_TYPE) {
            let ct_str = content_type
                .to_str()
                .map_err(|_| AxumJsonApiError::UnsupportedMediaType)?;
            // Strict check: must contain the media type.
            // NOTE: A robust parser would handle parameters like "; charset=utf-8",
            // but spec v1.1 mandates specifically "application/vnd.api+json"
            if !ct_str.contains(JSON_API_MEDIA_TYPE) {
                return Err(AxumJsonApiError::UnsupportedMediaType);
            }
        } else {
            // Spec says clients MUST send it with the header
            return Err(AxumJsonApiError::UnsupportedMediaType);
        }

        // 2. Validate Accept Header (Simplified for MVP)
        // Spec implies 406 if Accept exists but doesn't allow JSON:API.

        // 3. Parse Body
        let bytes = Bytes::from_request(req, state)
            .await
            .map_err(|_| AxumJsonApiError::InternalError)?;

        let doc: Document<T> = serde_json::from_slice(&bytes)?;

        Ok(JsonApiRequest(doc))
    }
}

// ------------------------------------------------------------------------
// 2. Single Resource Extractor
// Used for POST /resources (Creation) or PATCH /resources/1 (Update)
// Enforces that data is a Single Resource Object.
// ------------------------------------------------------------------------
pub struct JsonApiSingleExtractor<T>(pub ResourceObject<T>);

#[async_trait]
impl<S, T> FromRequest<S> for JsonApiSingleExtractor<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = AxumJsonApiError;

    async fn from_request(
        req: Request<axum::body::Body>,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        // Delegate parsing to the generic extractor
        let JsonApiRequest(doc) = JsonApiRequest::<T>::from_request(req, state).await?;

        // Validate structural rules
        match doc.data {
            Some(PrimaryData::Resources(Resources::Single(resource))) => {
                Ok(JsonApiSingleExtractor(resource))
            }
            Some(PrimaryData::Resources(Resources::Collection(_))) => {
                Err(AxumJsonApiError::BadRequest(
                    "Expected a single resource object, found a collection.".to_string(),
                ))
            }
            Some(PrimaryData::Linkage(_)) => Err(AxumJsonApiError::BadRequest(
                "Expected a resource object, found resource linkage.".to_string(),
            )),
            None => Err(AxumJsonApiError::BadRequest(
                "Primary data is missing.".to_string(),
            )),
        }
    }
}

// ------------------------------------------------------------------------
// 3. Relationship Extractor
// Used for relationship endpoints (PATCH /articles/1/relationships/tags)
// Enforces that data is Resource Identifier(s) (Linkage).
// ------------------------------------------------------------------------
pub struct JsonApiRelationshipExtractor(ResourceLinkage);

#[async_trait]
impl<S> FromRequest<S> for JsonApiRelationshipExtractor
where
    S: Send + Sync,
{
    type Rejection = AxumJsonApiError;

    async fn from_request(
        req: Request<axum::body::Body>,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        // T is generic Value because we don't care about attributes here, only IDs
        let JsonApiRequest(doc) =
            JsonApiRequest::<serde_json::Value>::from_request(req, state).await?;

        match doc.data {
            Some(PrimaryData::Linkage(linkage)) => Ok(JsonApiRelationshipExtractor(linkage)),
            Some(PrimaryData::Resources(_)) => Err(AxumJsonApiError::BadRequest(
                "Expected resource linkage (IDs), found full resource objects.".to_string(),
            )),
            None => {
                // Note: Spec allows clearing relationships with null, which is handled in Linkage::None
                // But strictly, 'data' key must be present.
                Err(AxumJsonApiError::BadRequest(
                    "Primary data is missing.".to_string(),
                ))
            }
        }
    }
}
