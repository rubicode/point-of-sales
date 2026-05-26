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
        .route("/api/inventory/movements", get(handlers::list_handler))
        .route("/api/inventory/adjust", post(handlers::adjust_stock_handler))
}
