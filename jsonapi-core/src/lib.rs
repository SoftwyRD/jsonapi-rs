pub mod builder;
pub mod query;
pub mod types;

// Re-export core types for easy access at the crate root
pub use builder::JsonApiResponse;
pub use query::Query;
pub use types::document::Document;
pub use types::error::JsonApiError;
pub use types::resource::{JsonApiResource, ResourceIdentifier, ResourceObject};
