use actix_web::{web, HttpResponse};
use chrono::Utc;
use uuid::Uuid;

use crate::state::AppState;
use shared::{
    errors::ApiError, CreateItemRequest, Item, UpdateItemRequest,
};

pub async fn create_item(
    state: web::Data<AppState>,
    req: web::Json<CreateItemRequest>,
) -> HttpResponse {
    if req.name.trim().is_empty() {
        let (status, err) = ApiError::NameCannotBeEmpty.to_response();
        return HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err);
    }

    let item = Item {
        id: Uuid::new_v4(),
        name: req.name.clone(),
        value: req.value,
        created_at: Utc::now(),
    };

    {
        let mut store = match state.store.lock() {
            Ok(s) => s,
            Err(_) => {
                let (status, err) = ApiError::MutexPoisoned.to_response();
                return HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err);
            }
        };
        store.insert(item.id, item.clone());
    }

    HttpResponse::Created().json(item)
}

pub async fn list_items(state: web::Data<AppState>) -> HttpResponse {
    let store = match state.store.lock() {
        Ok(s) => s,
        Err(_) => {
            let (status, err) = ApiError::MutexPoisoned.to_response();
            return HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err);
        }
    };
    let items: Vec<Item> = store.values().cloned().collect();
    HttpResponse::Ok().json(items)
}

pub async fn get_item(state: web::Data<AppState>, path: web::Path<String>) -> HttpResponse {
    let id_str = path.into_inner();
    let id = match Uuid::parse_str(&id_str) {
        Ok(u) => u,
        Err(e) => {
            let (status, err) = ApiError::InvalidUuid(e.to_string()).to_response();
            return HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err);
        }
    };

    let store = match state.store.lock() {
        Ok(s) => s,
        Err(_) => {
            let (status, err) = ApiError::MutexPoisoned.to_response();
            return HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err);
        }
    };

    match store.get(&id) {
        Some(item) => HttpResponse::Ok().json(item.clone()),
        None => {
            let (status, err) = ApiError::ItemNotFound.to_response();
            HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err)
        }
    }
}

pub async fn update_item(
    state: web::Data<AppState>,
    path: web::Path<String>,
    req: web::Json<UpdateItemRequest>,
) -> HttpResponse {
    let id_str = path.into_inner();
    let id = match Uuid::parse_str(&id_str) {
        Ok(u) => u,
        Err(e) => {
            let (status, err) = ApiError::InvalidUuid(e.to_string()).to_response();
            return HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err);
        }
    };

    let mut store = match state.store.lock() {
        Ok(s) => s,
        Err(_) => {
            let (status, err) = ApiError::MutexPoisoned.to_response();
            return HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err);
        }
    };

    match store.get_mut(&id) {
        Some(item) => {
            if let Some(name) = &req.name {
                if name.trim().is_empty() {
                    let (status, err) = ApiError::NameCannotBeEmpty.to_response();
                    return HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err);
                }
                item.name = name.clone();
            }
            if let Some(value) = req.value {
                item.value = value;
            }
            HttpResponse::Ok().json(item.clone())
        }
        None => {
            let (status, err) = ApiError::ItemNotFound.to_response();
            HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err)
        }
    }
}

pub async fn delete_item(state: web::Data<AppState>, path: web::Path<String>) -> HttpResponse {
    let id_str = path.into_inner();
    let id = match Uuid::parse_str(&id_str) {
        Ok(u) => u,
        Err(e) => {
            let (status, err) = ApiError::InvalidUuid(e.to_string()).to_response();
            return HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err);
        }
    };

    let mut store = match state.store.lock() {
        Ok(s) => s,
        Err(_) => {
            let (status, err) = ApiError::MutexPoisoned.to_response();
            return HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err);
        }
    };

    match store.remove(&id) {
        Some(_) => HttpResponse::NoContent().finish(),
        None => {
            let (status, err) = ApiError::ItemNotFound.to_response();
            HttpResponse::build(actix_web::http::StatusCode::from_u16(status).unwrap()).json(err)
        }
    }
}
