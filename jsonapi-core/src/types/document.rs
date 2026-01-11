use super::error::JsonApiError;
use super::links::Links;
use super::meta::Meta;
use super::resource::{ResourceLinkage, ResourceObject};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The Top-Level JSON:API Document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document<T> {
    // Data and errors are mutually exclusive in spec,
    // but represented as Options here for Serde.
    // The Builder will enforce exclusivity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<PrimaryData<T>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<JsonApiError>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub jsonapi: Option<JsonApiInfo>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,

    // Included resources.
    // Uses serde_json::Value because 'included' is often heterogeneous.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub included: Option<Vec<ResourceObject<serde_json::Value>>>,

    #[serde(flatten)]
    pub extensions: HashMap<String, serde_json::Value>,
}

/// Represents the `data` field.
/// It can be Resources (standard) or Linkage (relationship manipulation).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PrimaryData<T> {
    Resources(Resources<T>),
    Linkage(ResourceLinkage),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Resources<T> {
    Single(Box<ResourceObject<T>>),
    Collection(Vec<ResourceObject<T>>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonApiInfo {
    // Defaults to "1.1" in logic, but here it's a string.
    pub version: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
}

// Helpers for the Extractors to use later
impl<T> Document<T> {
    pub fn is_error(&self) -> bool {
        self.errors.is_some()
    }

    pub fn has_data(&self) -> bool {
        self.data.is_some()
    }
}
