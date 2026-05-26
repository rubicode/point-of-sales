use axum::{
    routing::{get, post},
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
        .route("/api/sales", get(handlers::list_handler).post(handlers::checkout_handler))
        .route("/api/sales/:id", get(handlers::get_handler))
}
