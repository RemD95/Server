use shared::Item;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use uuid::Uuid;

pub type InnerStore = HashMap<Uuid, Item>;

#[derive(Clone)]
pub struct AppState {
    pub store: Arc<Mutex<InnerStore>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}
