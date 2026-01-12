use crate::types::{
    links::{HrefLang, Link, LinkObject},
    meta::Meta,
};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Default)]
pub struct LinkObjectBuilder {
    link: LinkObject,
}

impl LinkObjectBuilder {
    pub fn new(href: impl Into<String>) -> Self {
        Self {
            link: LinkObject {
                href: href.into(),
                rel: None,
                describedby: None,
                title: None,
                type_: None,
                hreflang: None,
                meta: None,
                extensions: HashMap::default(),
            },
        }
    }

    pub fn rel(mut self, rel: impl Into<String>) -> Self {
        self.link.rel = Some(rel.into());
        self
    }

    pub fn describedby(mut self, link: impl Into<Link>) -> Self {
        self.link.describedby = Some(Box::new(link.into()));
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.link.title = Some(title.into());
        self
    }

    pub fn type_(mut self, type_: impl Into<String>) -> Self {
        self.link.type_ = Some(type_.into());
        self
    }

    pub fn hreflang(mut self, hreflang: HrefLang) -> Self {
        self.link.hreflang = Some(hreflang);
        self
    }

    pub fn meta(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        let meta = self.link.meta.get_or_insert(Meta::default());
        meta.insert(key.into(), value.into());
        self
    }

    pub fn extension(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.link.extensions.insert(key.into(), value.into());
        self
    }

    pub fn build(self) -> LinkObject {
        self.link
    }
}
