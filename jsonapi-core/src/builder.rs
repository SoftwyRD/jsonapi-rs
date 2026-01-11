use crate::types::{
    document::{Document, JsonApiInfo, PrimaryData, Resources},
    error::{ErrorSource, JsonApiError},
    links::{Link, Links},
    meta::Meta,
    resource::{
        JsonApiResource, Relationship, Relationships, ResourceIdentifier, ResourceLinkage,
        ResourceObject,
    },
};
use serde::Serialize;
use serde_json::Value;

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

pub trait DocumentBuilder<T, I> {
    // Accessor for the mutable document
    fn document_mut(&mut self) -> &mut Document<T, I>;

    // Default implementations for shared logic
    fn link(mut self, rel: impl Into<String>, href: impl Into<String>) -> Self
    where
        Self: Sized,
    {
        let links = self.document_mut().links.get_or_insert(Links::default());
        links.0.insert(rel.into(), Link::Url(href.into()));
        self
    }

    fn meta(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self
    where
        Self: Sized,
    {
        let meta = self.document_mut().meta.get_or_insert(Meta::default());
        meta.insert(key.into(), value.into());
        self
    }

    fn profile(mut self, uri: impl Into<String>) -> Self
    where
        Self: Sized,
    {
        let info = self
            .document_mut()
            .jsonapi
            .get_or_insert(JsonApiInfo::default());
        let profiles = info.profile.get_or_insert(Vec::new());
        profiles.push(uri.into());
        self
    }
}

// Then implementations become trivial:
impl<T: Serialize, I: Serialize> DocumentBuilder<T, I> for SingleResourceBuilder<T, I> {
    fn document_mut(&mut self) -> &mut Document<T, I> {
        &mut self.document
    }
}

// -----------------------------------------------------------------------
// Builder for Single Resource
// -----------------------------------------------------------------------
pub struct SingleResourceBuilder<T, I = Value> {
    data: ResourceObject<T>,
    document: Document<T, I>,
}

impl<T: Serialize> SingleResourceBuilder<T, Value> {
    pub fn include<R>(mut self, resource: R) -> Self
    where
        R: JsonApiResource + Serialize,
    {
        let typed_obj = ResourceObject::from_resource(resource);
        // Serialize to Value for the default generic case
        let attributes_val = serde_json::to_value(typed_obj.attributes)
            .expect("Failed to serialize included resource attributes");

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

        let included = self.document.included.get_or_insert(Vec::new());
        included.push(generic_obj);
        self
    }

    pub fn relationship(mut self, name: impl Into<String>, rel: Relationship) -> Self {
        let rels = self.data.relationships.get_or_insert(Relationships::new());
        rels.insert(name.into(), rel);
        self
    }

    pub fn build(mut self) -> Document<T, Value> {
        self.document.data = Some(PrimaryData::Resources(Resources::Single(Box::new(
            self.data,
        ))));
        self.document
    }
}

// -----------------------------------------------------------------------
// Builder for Collections
// -----------------------------------------------------------------------
pub struct CollectionBuilder<T, I = Value> {
    data: Vec<ResourceObject<T>>,
    document: Document<T, I>,
}

impl<T: Serialize, I: Serialize> DocumentBuilder<T, I> for CollectionBuilder<T, I> {
    fn document_mut(&mut self) -> &mut Document<T, I> {
        &mut self.document
    }
}

impl<T: Serialize> CollectionBuilder<T, Value> {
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

        let included = self.document.included.get_or_insert(Vec::new());
        included.push(generic_obj);
        self
    }

    pub fn build(mut self) -> Document<T, Value> {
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

impl DocumentBuilder<(), Value> for ErrorBuilder {
    fn document_mut(&mut self) -> &mut Document<(), Value> {
        &mut self.document
    }
}

impl ErrorBuilder {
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
        let source = self.error.source.get_or_insert(ErrorSource {
            pointer: None,
            parameter: None,
            header: None,
        });
        source.pointer = Some(pointer.into());
        self
    }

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

    pub fn to_many(mut self, identifiers: Vec<ResourceIdentifier>) -> Self {
        self.relationship.data = Some(ResourceLinkage::Many(identifiers));
        self
    }

    pub fn link(mut self, rel: impl Into<String>, href: impl Into<String>) -> Self {
        let links = self.relationship.links.get_or_insert(Links::default());
        links.0.insert(rel.into(), Link::Url(href.into()));
        self
    }

    pub fn finish(self) -> Relationship {
        self.relationship
    }
}
