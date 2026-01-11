use crate::types::{
    error::{ErrorSource, JsonApiError},
    links::Link,
};
use serde_json::Value;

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

    pub fn source_parameter(mut self, parameter: impl Into<String>) -> Self {
        let source = self.error.source.get_or_insert(ErrorSource {
            pointer: None,
            parameter: None,
            header: None,
        });
        source.parameter = Some(parameter.into());
        self
    }

    pub fn meta(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        let meta = self.error.meta.get_or_insert(Default::default());
        meta.insert(key.into(), value.into());
        self
    }

    pub fn link(mut self, rel: impl Into<String>, href: impl Into<String>) -> Self {
        let links = self.error.links.get_or_insert(Default::default());
        links.0.insert(rel.into(), Link::Url(href.into()));
        self
    }

    pub fn build(self) -> JsonApiError {
        self.error
    }
}
