use axum::{
    routing::get,
    Router,
};
use sqlx::PgPool;

pub mod dtos;
pub mod handlers;
pub mod services;

pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/api/reports/dashboard", get(handlers::get_dashboard_handler))
        .route("/api/reports/transactions", get(handlers::get_transaction_report_handler))
}
