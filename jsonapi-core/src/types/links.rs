use super::meta::Meta;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A Link can be a simple URL string or a detailed Link Object.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Link {
    Url(String),
    Object(Box<LinkObject>),
}

impl From<String> for Link {
    fn from(value: String) -> Self {
        Link::Url(value)
    }
}

impl From<&str> for Link {
    fn from(value: &str) -> Self {
        Link::Url(value.to_string())
    }
}

impl From<LinkObject> for Link {
    fn from(value: LinkObject) -> Self {
        Link::Object(Box::new(value))
    }
}

/// A "link object" as defined in Spec v1.1.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct LinkObject {
    pub href: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub rel: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub describedby: Option<Box<Link>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub hreflang: Option<HrefLang>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,

    // Captures Extension-specific fields inside the Link Object
    #[serde(flatten)]
    pub extensions: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum HrefLang {
    Single(String),
    Multiple(Vec<String>),
}

/// A collection of links (e.g., "self", "next", "prev").
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Links(pub HashMap<String, Link>);
