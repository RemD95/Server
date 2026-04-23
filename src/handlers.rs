/*  */
use actix_web::{web, HttpResponse};
use chrono::Utc;
use uuid::Uuid;

use crate::state::AppState;
use shared::{CreateItemRequest, ErrorResponse, Item, UpdateItemRequest};

/// POST /items
pub async fn create_item(
    state: web::Data<AppState>,
    req: web::Json<CreateItemRequest>,
) -> HttpResponse {
    // minimal validation
    if req.name.trim().is_empty() {
        let err = ErrorResponse {
            message: "name cannot be empty".into(),
            code: None,
        };
        return HttpResponse::BadRequest().json(err);
    }

    let item = Item {
        id: Uuid::new_v4(),
        name: req.name.clone(),
        value: req.value,
        created_at: Utc::now(),
    };

    // lock and insert
    {
        let mut store = state.store.lock().expect("mutex poisoned");
        store.insert(item.id, item.clone());
    }

    HttpResponse::Created().json(item)
}

/// GET /items
pub async fn list_items(state: web::Data<AppState>) -> HttpResponse {
    let store = state.store.lock().expect("mutex poisoned");
    let items: Vec<Item> = store.values().cloned().collect();
    HttpResponse::Ok().json(items)
}

/// GET /items/{id}
pub async fn get_item(state: web::Data<AppState>, path: web::Path<String>) -> HttpResponse {
    let id_str = path.into_inner();
    let id = match Uuid::parse_str(&id_str) {
        Ok(u) => u,
        Err(_) => {
            let err = ErrorResponse {
                message: "invalid uuid".into(),
                code: None,
            };
            return HttpResponse::BadRequest().json(err);
        }
    };

    let store = state.store.lock().expect("mutex poisoned");
    match store.get(&id) {
        Some(item) => HttpResponse::Ok().json(item.clone()),
        None => HttpResponse::NotFound().json(ErrorResponse {
            message: "item not found".into(),
            code: None,
        }),
    }
}

/// PUT /items/{id}
pub async fn update_item(
    state: web::Data<AppState>,
    path: web::Path<String>,
    req: web::Json<UpdateItemRequest>,
) -> HttpResponse {
    let id_str = path.into_inner();
    let id = match Uuid::parse_str(&id_str) {
        Ok(u) => u,
        Err(_) => {
            let err = ErrorResponse {
                message: "invalid uuid".into(),
                code: None,
            };
            return HttpResponse::BadRequest().json(err);
        }
    };

    let mut store = state.store.lock().expect("mutex poisoned");
    match store.get_mut(&id) {
        Some(item) => {
            if let Some(name) = &req.name {
                if name.trim().is_empty() {
                    let err = ErrorResponse {
                        message: "name cannot be empty".into(),
                        code: None,
                    };
                    return HttpResponse::BadRequest().json(err);
                }
                item.name = name.clone();
            }
            if let Some(value) = req.value {
                item.value = value;
            }
            HttpResponse::Ok().json(item.clone())
        }
        None => HttpResponse::NotFound().json(ErrorResponse {
            message: "item not found".into(),
            code: None,
        }),
    }
}

/// DELETE /items/{id}
pub async fn delete_item(state: web::Data<AppState>, path: web::Path<String>) -> HttpResponse {
    let id_str = path.into_inner();
    let id = match Uuid::parse_str(&id_str) {
        Ok(u) => u,
        Err(_) => {
            let err = ErrorResponse {
                message: "invalid uuid".into(),
                code: None,
            };
            return HttpResponse::BadRequest().json(err);
        }
    };

    let mut store = state.store.lock().expect("mutex poisoned");
    match store.remove(&id) {
        Some(_) => HttpResponse::NoContent().finish(),
        None => HttpResponse::NotFound().json(ErrorResponse {
            message: "item not found".into(),
            code: None,
        }),
    }
}
