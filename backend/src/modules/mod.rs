use axum::Router;
use sqlx::PgPool;

pub mod auth;
pub mod categories;
pub mod suppliers;
pub mod products;
pub mod inventory;
pub mod sales;
pub mod expenses;
pub mod reports;
pub mod purchases;

pub fn router() -> Router<PgPool> {
    Router::new()
        .merge(auth::router())
        .merge(categories::router())
        .merge(suppliers::router())
        .merge(products::router())
        .merge(inventory::router())
        .merge(sales::router())
        .merge(expenses::router())
        .merge(reports::router())
        .merge(purchases::router())
}
