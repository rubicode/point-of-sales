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
        .route("/api/auth/register", post(handlers::register_handler))
        .route("/api/auth/login", post(handlers::login_handler))
        .route("/api/auth/refresh", post(handlers::refresh_handler))
        .route("/api/auth/profile", get(handlers::profile_handler))
        .route("/api/auth/logout", post(handlers::logout_handler))
}
