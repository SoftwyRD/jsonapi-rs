use crate::types::{
    links::{Link, Links},
    resource::{Relationship, RelationshipError, ResourceIdentifier, ResourceLinkage},
};
use serde_json::Value;

// -----------------------------------------------------------------------
// Resource Identifier Builder
// -----------------------------------------------------------------------
pub struct ResourceIdentifierBuilder {
    identifier: ResourceIdentifier,
}

impl ResourceIdentifierBuilder {
    pub fn new(type_: impl Into<String>) -> Self {
        Self {
            identifier: ResourceIdentifier {
                type_: type_.into(),
                id: None,
                lid: None,
                meta: None,
            },
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.identifier.id = Some(id.into());
        self
    }

    pub fn lid(mut self, lid: impl Into<String>) -> Self {
        self.identifier.lid = Some(lid.into());
        self
    }

    pub fn meta(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        let meta = self.identifier.meta.get_or_insert(Default::default());
        meta.insert(key.into(), value.into());
        self
    }

    pub fn build(self) -> ResourceIdentifier {
        self.identifier
    }
}

// -----------------------------------------------------------------------
// Relationship Builder
// -----------------------------------------------------------------------
#[derive(Default)]
pub struct RelationshipBuilder {
    relationship: Relationship,
}

impl RelationshipBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn data(mut self, data: ResourceLinkage) -> Self {
        self.relationship.data = Some(data);
        self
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

    pub fn link(mut self, rel: impl Into<String>, href: impl Into<Link>) -> Self {
        let links = self.relationship.links.get_or_insert(Links::default());
        links.0.insert(rel.into(), href.into());
        self
    }

    pub fn meta(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        let meta = self.relationship.meta.get_or_insert(Default::default());
        meta.insert(key.into(), value.into());
        self
    }

    pub fn extension(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.relationship
            .extensions
            .insert(key.into(), value.into());
        self
    }

    pub fn finish(self) -> Relationship {
        self.relationship
    }

    pub fn try_finish(self) -> Result<Relationship, RelationshipError> {
        if self.relationship.links.is_none()
            && self.relationship.data.is_none()
            && self.relationship.meta.is_none()
        {
            Err(RelationshipError::MissingDataLinksOrMeta)
        } else {
            Ok(self.relationship)
        }
    }
}
