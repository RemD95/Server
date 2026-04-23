mod handlers;
mod routes;
mod state;

use crate::state::AppState;
use actix_web::{web, App, HttpServer};
use tracing_subscriber;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logging/tracing
    tracing_subscriber::fmt::init();

    // build app state
    let state = AppState::new();

    let bind_addr = "127.0.0.1:8080";

    println!("Starting server at http://{}", bind_addr);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state.clone()))
            .configure(routes::configure)
    })
    .bind(bind_addr)?
    .run()
    .await
}
