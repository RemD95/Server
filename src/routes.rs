use crate::handlers;
use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/items")
            .route("", web::post().to(handlers::create_item))
            .route("", web::get().to(handlers::list_items))
            .route("/{id}", web::get().to(handlers::get_item))
            .route("/{id}", web::put().to(handlers::update_item))
            .route("/{id}", web::delete().to(handlers::delete_item)),
    );
}
