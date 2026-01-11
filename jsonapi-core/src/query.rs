use std::collections::HashMap;
use thiserror::Error;
use url::Url;

#[derive(Debug, Clone, Default)]
pub struct Query {
    pub include: Option<Vec<String>>,
    pub fields: HashMap<String, Vec<String>>, // type -> [fields]
    pub sort: Option<Vec<String>>,
    pub page: HashMap<String, String>, // key -> value (e.g. "limit" -> "10")
    pub filter: HashMap<String, String>, // key -> value
}

#[derive(Debug, Error)]
pub enum QueryError {
    #[error("Invalid query parameter: {0}")]
    InvalidParameter(String),
    #[error("Failed to parse URL")]
    UrlParseError,
}

impl Query {
    /// Parses a standard URL query string.
    pub fn from_str(query_string: &str) -> Result<Self, QueryError> {
        // We use a dummy base because standard parsers expect a full URL
        let url = Url::parse(&format!("http://localhost/?{}", query_string))
            .map_err(|_| QueryError::UrlParseError)?;

        Self::from_url_pairs(url.query_pairs())
    }

    pub fn from_url_pairs(pairs: url::form_urlencoded::Parse) -> Result<Self, QueryError> {
        let mut q = Query::default();

        for (key, value) in pairs {
            let key = key.to_string();
            let value = value.to_string();

            if key == "include" {
                q.include = Some(value.split(',').map(|s| s.trim().to_string()).collect());
            } else if key == "sort" {
                q.sort = Some(value.split(',').map(|s| s.trim().to_string()).collect());
            } else if let Some(rest) = key.strip_prefix("fields[") {
                if let Some(type_name) = rest.strip_suffix(']') {
                    let fields: Vec<String> =
                        value.split(',').map(|s| s.trim().to_string()).collect();
                    q.fields.insert(type_name.to_string(), fields);
                    continue;
                }
            } else if key.starts_with("page[") && key.ends_with(']') {
                // Parse page[key]
                let page_key = &key[5..key.len() - 1];
                q.page.insert(page_key.to_string(), value);
            } else if key.starts_with("filter") {
                // Simple filter parsing (filter[x] or just filter)
                // Note: The spec allows "filter" family. We store the raw key for the user to handle.
                q.filter.insert(key, value);
            } else {
                // Spec allows implementation-specific params if they contain non-a-z chars.
                // We'll optionally ignore unknown ones or store them.
                // For now, strict: only standard families or valid extensions.
                // (Keeping simple for this phase)
            }
        }

        Ok(q)
    }
}
