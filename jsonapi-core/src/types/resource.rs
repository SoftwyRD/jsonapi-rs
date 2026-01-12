use super::links::Links;
use super::meta::Meta;
use crate::builders::{RelationshipBuilder, ResourceIdentifierBuilder};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// A trait for structs that can be converted into a Resource Object.
///
/// # Example
/// ```rust
/// use jsonapi_core::JsonApiResource;
///
/// struct User { id: i32, name: String }
/// impl JsonApiResource for User {
///     fn resource_type(&self) -> String { "users".to_string() }
///     fn id(&self) -> Option<String> { Some(self.id.to_string()) }
/// }
/// ```
pub trait JsonApiResource {
    fn resource_type(&self) -> String;
    fn id(&self) -> Option<String>;
    fn links(&self) -> Option<Links> {
        None
    }
    fn relationships(&self) -> Option<Relationships> {
        None
    }
}

// ----------------------------------------------------------------------
// 1. Resource Identifiers & Linkage
// ----------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResourceIdentifier {
    #[serde(rename = "type")]
    pub type_: String,

    // v1.1 allows omitting 'id' if 'lid' is present for creation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    // v1.1 feature: Local IDs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lid: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
}

impl ResourceIdentifier {
    pub fn builder(type_: impl Into<String>) -> ResourceIdentifierBuilder {
        ResourceIdentifierBuilder::new(type_)
    }
}

/// Resource Linkage MUST be one of: null, [], single RI, or array of RIs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ResourceLinkage {
    None,                          // null
    Single(ResourceIdentifier),    // { type, id }
    Many(Vec<ResourceIdentifier>), // [{ type, id }, ...]
}

// ----------------------------------------------------------------------
// 2. Resource Objects
// ----------------------------------------------------------------------

/// The main Resource Object.
/// T is the user's struct representing the `attributes` object.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceObject<T> {
    #[serde(rename = "type")]
    pub type_: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub lid: Option<String>,

    #[serde(bound(serialize = "T: Serialize", deserialize = "T: Deserialize<'de>"))]
    pub attributes: T,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationships: Option<Relationships>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,

    // Captures fields like "atomic:operations" or "@context"
    #[serde(flatten)]
    pub extensions: HashMap<String, serde_json::Value>,
}

// Helper implementation for wrapping
impl<T: JsonApiResource + Serialize> ResourceObject<T> {
    pub fn from_resource(resource: T) -> Self {
        Self {
            type_: resource.resource_type(),
            id: resource.id(),
            lid: None,
            attributes: resource,
            relationships: None,
            links: None,
            meta: None,
            extensions: HashMap::new(),
        }
    }
}

pub type Relationships = HashMap<String, Relationship>;

#[derive(Debug, Error)]
pub enum RelationshipError {
    #[error("Relationship must include at least one of links, data, or meta")]
    MissingDataLinksOrMeta,
}

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ResourceLinkage>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,

    #[serde(flatten)]
    pub extensions: HashMap<String, serde_json::Value>,
}

impl Relationship {
    pub fn builder() -> RelationshipBuilder {
        RelationshipBuilder::new()
    }
}
