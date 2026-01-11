use crate::types::{
    document::{Document, JsonApiInfo, PrimaryData, Resources},
    error::JsonApiError,
    links::{Link, Links},
    resource::{JsonApiResource, ResourceObject},
};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

/// The Entry Point for building responses.
pub struct JsonApiResponse;

impl JsonApiResponse {
    /// Start building a Success Document with a single resource.
    pub fn ok<T>(resource: T) -> SingleResourceBuilder<T>
    where
        T: JsonApiResource + Serialize,
    {
        let obj = ResourceObject::from_resource(resource);
        SingleResourceBuilder {
            data: obj,
            document: Document::default(),
        }
    }

    /// Start building a Success Document with a collection of resources.
    pub fn collection<T>(resources: Vec<T>) -> CollectionBuilder<T>
    where
        T: JsonApiResource + Serialize,
    {
        let objects = resources
            .into_iter()
            .map(ResourceObject::from_resource)
            .collect();

        CollectionBuilder {
            data: objects,
            document: Document::default(),
        }
    }

    /// Start building an Error Document.
    pub fn err(errors: Vec<JsonApiError>) -> ErrorBuilder {
        ErrorBuilder {
            errors,
            document: Document::default(),
        }
    }
}

// -----------------------------------------------------------------------
// Internal Default for Document to make builders cleaner
// -----------------------------------------------------------------------
impl<T> Default for Document<T> {
    fn default() -> Self {
        Self {
            data: None,
            errors: None,
            meta: None,
            jsonapi: Some(JsonApiInfo {
                version: "1.1".to_string(),
                ext: None,
                profile: None,
                meta: None,
            }),
            links: None,
            included: None,
            extensions: HashMap::new(),
        }
    }
}

// -----------------------------------------------------------------------
// Builder for Single Resource
// -----------------------------------------------------------------------
pub struct SingleResourceBuilder<T> {
    data: ResourceObject<T>,
    document: Document<T>,
}

impl<T: Serialize> SingleResourceBuilder<T> {
    /// Add a top-level link (e.g. "self").
    pub fn link(mut self, rel: impl Into<String>, href: impl Into<String>) -> Self {
        let mut links = self.document.links.unwrap_or_default();
        links.0.insert(rel.into(), Link::Url(href.into()));
        self.document.links = Some(links);
        self
    }

    /// Add a top-level meta field.
    pub fn meta(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        let mut meta = self.document.meta.unwrap_or_default();
        meta.insert(key.into(), value.into());
        self.document.meta = Some(meta);
        self
    }

    /// Include a related resource.
    /// Note: The included resource type is generic Value to allow heterogeneity.
    pub fn include<R>(mut self, resource: R) -> Self
    where
        R: JsonApiResource + Serialize,
    {
        // Convert the typed resource into a generic ResourceObject<Value>
        // distinct from the primary data type T
        let typed_obj = ResourceObject::from_resource(resource);

        // Serialize attributes to Value
        let attributes_val = serde_json::to_value(typed_obj.attributes)
            .expect("Failed to serialize included resource attributes");

        let generic_obj = ResourceObject {
            type_: typed_obj.type_,
            id: typed_obj.id,
            lid: typed_obj.lid,
            attributes: attributes_val, // <--- Value
            relationships: typed_obj.relationships,
            links: typed_obj.links,
            meta: typed_obj.meta,
            extensions: typed_obj.extensions,
        };

        let mut included = self.document.included.unwrap_or_default();
        included.push(generic_obj);
        self.document.included = Some(included);
        self
    }

    // TODO: Methods to modify the Primary Resource itself (relationships, links)
    // require the builder to expose methods that mutate `self.data`.

    /// Finalize and return the Document.
    pub fn build(mut self) -> Document<T> {
        self.document.data = Some(PrimaryData::Resources(Resources::Single(self.data)));
        self.document
    }
}

// -----------------------------------------------------------------------
// Builder for Collections
// -----------------------------------------------------------------------
pub struct CollectionBuilder<T> {
    data: Vec<ResourceObject<T>>,
    document: Document<T>,
}

impl<T: Serialize> CollectionBuilder<T> {
    pub fn link(mut self, rel: impl Into<String>, href: impl Into<String>) -> Self {
        let mut links = self.document.links.unwrap_or_default();
        links.0.insert(rel.into(), Link::Url(href.into()));
        self.document.links = Some(links);
        self
    }

    pub fn meta(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        let mut meta = self.document.meta.unwrap_or_default();
        meta.insert(key.into(), value.into());
        self.document.meta = Some(meta);
        self
    }

    pub fn include<R>(mut self, resource: R) -> Self
    where
        R: JsonApiResource + Serialize,
    {
        let typed_obj = ResourceObject::from_resource(resource);
        let attributes_val = serde_json::to_value(typed_obj.attributes).unwrap();

        let generic_obj = ResourceObject {
            type_: typed_obj.type_,
            id: typed_obj.id,
            lid: typed_obj.lid,
            attributes: attributes_val,
            relationships: typed_obj.relationships,
            links: typed_obj.links,
            meta: typed_obj.meta,
            extensions: typed_obj.extensions,
        };

        let mut included = self.document.included.unwrap_or_default();
        included.push(generic_obj);
        self.document.included = Some(included);
        self
    }

    pub fn build(mut self) -> Document<T> {
        self.document.data = Some(PrimaryData::Resources(Resources::Collection(self.data)));
        self.document
    }
}

// -----------------------------------------------------------------------
// Builder for Errors
// -----------------------------------------------------------------------
pub struct ErrorBuilder {
    errors: Vec<JsonApiError>,
    document: Document<()>, // Data is void for error documents
}

impl ErrorBuilder {
    pub fn meta(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        let mut meta = self.document.meta.unwrap_or_default();
        meta.insert(key.into(), value.into());
        self.document.meta = Some(meta);
        self
    }

    pub fn build(mut self) -> Document<()> {
        self.document.errors = Some(self.errors);
        self.document
    }
}
