use axum::{
    extract::{Path, State},
    routing::{get, patch, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// Import our crates
use jsonapi_axum::{
    response::JsonApiResponse, JsonApiRelationshipExtractor, JsonApiSingleExtractor,
};
use jsonapi_core::types::resource::JsonApiResource;

// -------------------------------------------------------------------------
// 1. Define the Domain Model
// -------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String, // Application ID
    pub name: String,
    pub email: String,
    pub active: bool,
}

// 2. Implement the Trait (This maps your struct to JSON:API "type" and "id")
impl JsonApiResource for User {
    fn resource_type(&self) -> String {
        "users".to_string()
    }

    fn id(&self) -> Option<String> {
        Some(self.id.clone())
    }
}

// Simple In-Memory DB
type Db = Arc<Mutex<HashMap<String, User>>>;

// -------------------------------------------------------------------------
// 3. Define Handlers
// -------------------------------------------------------------------------

/// POST /users
/// Usage: Accepts a single resource object.
/// DX: The extractor ensures we only get here if the JSON is valid,
/// the headers are correct, and the data is a single object (not a list).
async fn create_user(
    State(db): State<Db>,
    // The Extractor unwraps the Request -> Document -> ResourceObject -> User
    JsonApiSingleExtractor(resource): JsonApiSingleExtractor<User>,
) -> JsonApiResponse<User> {
    // Logic: Save to DB
    let user = resource.attributes; // 'attributes' holds our User struct
                                    // Note: In a real app, you'd handle 'lid' (local id) or generate a server-side ID.
                                    // Here we assume the client sent an ID or we generate one.

    db.lock().unwrap().insert(user.id.clone(), user.clone());

    // DX: Fluent Response Builder
    let doc = jsonapi::builder::JsonApiResponse::ok(user)
        .link("self", "/users/1") // Add top-level links easily
        .meta("status", "created")
        .build();

    // Wrap in response adapter
    JsonApiResponse(doc)
}

/// GET /users/:id
async fn get_user(Path(id): Path<String>, State(db): State<Db>) -> JsonApiResponse<User> {
    let db = db.lock().unwrap();

    if let Some(user) = db.get(&id) {
        // Success: Return the user
        let doc = jsonapi::builder::JsonApiResponse::ok(user.clone())
            .link("self", format!("/users/{}", id))
            .build();

        JsonApiResponse(doc)
    } else {
        // Error: Return a JSON:API Error Document
        let error = jsonapi::types::error::JsonApiError {
            status: Some("404".to_string()),
            title: Some("User Not Found".to_string()),
            detail: Some(format!("No user found with id {}", id)),
            ..Default::default()
        };

        let doc = jsonapi::builder::JsonApiResponse::err(vec![error]).build();
        JsonApiResponse(doc)
    }
}

/// PATCH /users/:id/relationships/groups
/// Usage: Updates relationships (does not require parsing the full User object)
async fn update_groups(
    Path(id): Path<String>,
    // The Extractor gives us strictly the Linkage (IDs), not attributes.
    JsonApiRelationshipExtractor(linkage): JsonApiRelationshipExtractor,
) -> JsonApiResponse<()> {
    // Response has no primary data

    println!(
        "Updating groups for user {} with linkage: {:?}",
        id, linkage
    );

    // Logic: Process the IDs in 'linkage' (e.g. update join table)

    // Return 200 OK with null data (or 204 No Content if prefered)
    let doc = jsonapi::builder::JsonApiResponse::ok(())
        .meta("message", "Relationships updated")
        .build();

    JsonApiResponse(doc)
}

// -------------------------------------------------------------------------
// 4. Main Entry Point
// -------------------------------------------------------------------------

#[tokio::main]
async fn main() {
    let db = Arc::new(Mutex::new(HashMap::new()));

    let app = Router::new()
        .route("/users", post(create_user))
        .route("/users/:id", get(get_user))
        .route("/users/:id/relationships/groups", patch(update_groups))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}
