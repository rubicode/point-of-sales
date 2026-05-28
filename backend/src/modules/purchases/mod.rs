use axum::{
    routing::get,
    Router,
};
use sqlx::PgPool;

pub mod dtos;
pub mod models;
pub mod handlers;
pub mod repositories;
pub mod services;

pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/api/purchases", get(handlers::list_handler).post(handlers::create_handler))
        .route("/api/purchases/:id", get(handlers::get_handler))
        .route("/api/purchases/:id/status", axum::routing::put(handlers::update_status_handler))
}
