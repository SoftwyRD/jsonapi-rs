use crate::types::{
    document::{Document, JsonApiInfo, PrimaryData, Resources},
    error::{ErrorSource, JsonApiError},
    links::{Link, Links},
    resource::{
        JsonApiResource, Relationship, ResourceIdentifier, ResourceLinkage, ResourceObject,
    },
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

    /// Start building an Error Object
    pub fn build_error() -> JsonApiErrorBuilder {
        JsonApiErrorBuilder::new()
    }

    /// Start building a Relationship Object
    pub fn build_relationship() -> RelationshipBuilder {
        RelationshipBuilder::new()
    }

    /// Start building a Resource Identifier
    pub fn build_identifier(
        type_: impl Into<String>,
        id: impl Into<String>,
    ) -> ResourceIdentifierBuilder {
        ResourceIdentifierBuilder::new(type_, id)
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

// -----------------------------------------------------------------------
// Builder for JsonApiError Object
// -----------------------------------------------------------------------
#[derive(Default)]
pub struct JsonApiErrorBuilder {
    error: JsonApiError,
}

impl JsonApiErrorBuilder {
    /// Start a new Error Object builder
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.error.id = Some(id.into());
        self
    }

    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.error.status = Some(status.into());
        self
    }

    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.error.code = Some(code.into());
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.error.title = Some(title.into());
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.error.detail = Some(detail.into());
        self
    }

    pub fn source_pointer(mut self, pointer: impl Into<String>) -> Self {
        let mut source = self.error.source.unwrap_or(ErrorSource {
            pointer: None,
            parameter: None,
            header: None,
        });
        source.pointer = Some(pointer.into());
        self.error.source = Some(source);
        self
    }

    pub fn source_parameter(mut self, parameter: impl Into<String>) -> Self {
        let mut source = self.error.source.unwrap_or(ErrorSource {
            pointer: None,
            parameter: None,
            header: None,
        });
        source.parameter = Some(parameter.into());
        self.error.source = Some(source);
        self
    }

    pub fn meta(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        let mut meta = self.error.meta.unwrap_or_default();
        meta.insert(key.into(), value.into());
        self.error.meta = Some(meta);
        self
    }

    pub fn link(mut self, rel: impl Into<String>, href: impl Into<String>) -> Self {
        let mut links = self.error.links.unwrap_or_default();
        links.0.insert(rel.into(), Link::Url(href.into()));
        self.error.links = Some(links);
        self
    }

    /// Finish building and return the JsonApiError object.
    pub fn build(self) -> JsonApiError {
        self.error
    }
}

// -----------------------------------------------------------------------
// Builder for ResourceIdentifier
// -----------------------------------------------------------------------
pub struct ResourceIdentifierBuilder {
    identifier: ResourceIdentifier,
}

impl ResourceIdentifierBuilder {
    /// Start building a ResourceIdentifier. 'type' and 'id' are required foundations.
    pub fn new(type_: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            identifier: ResourceIdentifier {
                type_: type_.into(),
                id: Some(id.into()),
                lid: None,
                meta: None,
            },
        }
    }

    /// Set a Local ID (lid) - specific to v1.1
    pub fn lid(mut self, lid: impl Into<String>) -> Self {
        self.identifier.lid = Some(lid.into());
        self
    }

    pub fn meta(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        let mut meta = self.identifier.meta.unwrap_or_default();
        meta.insert(key.into(), value.into());
        self.identifier.meta = Some(meta);
        self
    }

    pub fn build(self) -> ResourceIdentifier {
        self.identifier
    }
}

// -----------------------------------------------------------------------
// Builder for Relationship Objects
// -----------------------------------------------------------------------
#[derive(Default)]
pub struct RelationshipBuilder {
    relationship: Relationship,
}

impl RelationshipBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the data directly (using ResourceLinkage enum)
    pub fn data(mut self, data: ResourceLinkage) -> Self {
        self.relationship.data = Some(data);
        self
    }

    /// Helper: Set data to a single resource (To-One)
    pub fn to_one(mut self, type_: impl Into<String>, id: impl Into<String>) -> Self {
        let id_obj = ResourceIdentifier {
            type_: type_.into(),
            id: Some(id.into()),
            lid: None,
            meta: None,
        };
        self.relationship.data = Some(ResourceLinkage::Single(id_obj));
        self
    }

    /// Helper: Set data to multiple resources (To-Many)
    pub fn to_many(mut self, identifiers: Vec<ResourceIdentifier>) -> Self {
        self.relationship.data = Some(ResourceLinkage::Many(identifiers));
        self
    }

    /// Add a relationship link (e.g., "self", "related")
    pub fn link(mut self, rel: impl Into<String>, href: impl Into<String>) -> Self {
        let mut links = self.relationship.links.unwrap_or_default();
        links.0.insert(rel.into(), Link::Url(href.into()));
        self.relationship.links = Some(links);
        self
    }

    pub fn meta(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        let mut meta = self.relationship.meta.unwrap_or_default();
        meta.insert(key.into(), value.into());
        self.relationship.meta = Some(meta);
        self
    }

    /// Add an extension field (flattened)
    pub fn extension(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.relationship
            .extensions
            .insert(key.into(), value.into());
        self
    }

    pub fn build(self) -> Relationship {
        self.relationship
    }
}
