use shared::Item;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use uuid::Uuid;

/// In-memory store type: HashMap<Uuid, Item> guarded by a std::sync::Mutex.
/// Wrapped in Arc via actix_web::web::Data when injected in handlers.
pub type InnerStore = HashMap<Uuid, Item>;

#[derive(Clone)]
pub struct AppState {
    /// store: Mutex protecting the HashMap
    pub store: Arc<Mutex<InnerStore>>,
    // in futuro potresti aggiungere qui client http, config, metrics, ecc.
}

impl AppState {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}
