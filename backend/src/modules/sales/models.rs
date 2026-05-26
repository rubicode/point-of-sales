use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use rust_decimal::Decimal;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Sale {
    pub id: Uuid,
    pub store_id: Uuid,
    pub cashier_id: Uuid,
    pub invoice_number: String,
    pub subtotal: Decimal,
    pub discount_amount: Decimal,
    pub grand_total: Decimal,
    pub payment_amount: Decimal,
    pub change_amount: Decimal,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct SaleItem {
    pub id: Uuid,
    pub store_id: Uuid,
    pub sale_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub subtotal: Decimal,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct SaleItemWithProduct {
    pub id: Uuid,
    pub store_id: Uuid,
    pub sale_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub product_sku: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub subtotal: Decimal,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct SaleWithCashier {
    pub id: Uuid,
    pub store_id: Uuid,
    pub cashier_id: Uuid,
    pub cashier_name: String,
    pub invoice_number: String,
    pub subtotal: Decimal,
    pub discount_amount: Decimal,
    pub grand_total: Decimal,
    pub payment_amount: Decimal,
    pub change_amount: Decimal,
    pub created_at: DateTime<Utc>,
}
