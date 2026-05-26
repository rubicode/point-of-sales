use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};

#[derive(Debug, Deserialize, Validate)]
pub struct SaleItemRequest {
    pub product_id: Uuid,
    
    #[validate(range(min = 1, message = "Quantity must be at least 1"))]
    pub quantity: i32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct SaleRequest {
    #[validate(nested)]
    pub items: Vec<SaleItemRequest>,
    
    pub discount_amount: Option<Decimal>,
    
    pub payment_amount: Decimal,
}

#[derive(Debug, Serialize)]
pub struct SaleItemResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub product_sku: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub subtotal: Decimal,
}

#[derive(Debug, Serialize)]
pub struct SaleResponse {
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
    pub items: Vec<SaleItemResponse>,
}
