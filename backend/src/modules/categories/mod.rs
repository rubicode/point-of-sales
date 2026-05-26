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
        .route("/api/categories", get(handlers::list_handler).post(handlers::create_handler))
        .route(
            "/api/categories/:id",
            get(handlers::get_handler)
                .put(handlers::update_handler)
                .delete(handlers::delete_handler),
        )
}
