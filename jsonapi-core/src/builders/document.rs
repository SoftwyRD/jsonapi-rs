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

// -----------------------------------------------------------------------
// Trait: DocumentBuilder (DRY)
// -----------------------------------------------------------------------
pub trait DocumentBuilder<T, I> {
    fn document_mut(&mut self) -> &mut Document<T, I>;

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
        let info = self.document_mut().jsonapi.get_or_insert(JsonApiInfo {
            version: "1.1".into(),
            ext: None,
            profile: None,
            meta: None,
        });
        let profiles = info.profile.get_or_insert(Vec::new());
        profiles.push(uri.into());
        self
    }
}

// -----------------------------------------------------------------------
// The Entry Point
// -----------------------------------------------------------------------
pub struct JsonApiResponse;

impl JsonApiResponse {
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

    pub fn err(errors: Vec<JsonApiError>) -> ErrorBuilder {
        ErrorBuilder {
            errors,
            document: Document::default(),
        }
    }
}

// -----------------------------------------------------------------------
// Single Resource Builder
// -----------------------------------------------------------------------
pub struct SingleResourceBuilder<T, I = Value> {
    data: ResourceObject<T>,
    document: Document<T, I>,
}

impl<T: Serialize, I: Serialize> DocumentBuilder<T, I> for SingleResourceBuilder<T, I> {
    fn document_mut(&mut self) -> &mut Document<T, I> {
        &mut self.document
    }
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
// Collection Builder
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
// Error Document Builder
// -----------------------------------------------------------------------
pub struct ErrorBuilder {
    errors: Vec<JsonApiError>,
    document: Document<()>,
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
// Null Data Document Builder
// -----------------------------------------------------------------------
pub struct NullDataBuilder<I = Value> {
    document: Document<(), I>,
}

impl<I: Serialize> DocumentBuilder<(), I> for NullDataBuilder<I> {
    fn document_mut(&mut self) -> &mut Document<(), I> {
        &mut self.document
    }
}

impl NullDataBuilder<Value> {
    pub fn build(mut self) -> Document<()> {
        self.document.data = Some(PrimaryData::Null);
        self.document
    }
}
