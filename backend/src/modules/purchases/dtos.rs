use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};

#[derive(Debug, Deserialize, Validate)]
pub struct PurchaseOrderRequest {
    pub supplier_id: Uuid,

    pub invoice_number: Option<String>,

    #[validate(custom(function = "validate_status_option"))]
    pub status: Option<String>, // 'pending', 'completed', 'cancelled'

    #[validate(custom(function = "validate_items"))]
    pub items: Vec<PurchaseOrderItemRequest>,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct PurchaseOrderItemRequest {
    pub product_id: Uuid,

    #[validate(custom(function = "validate_quantity"))]
    pub quantity: i32,

    #[validate(custom(function = "validate_price"))]
    pub unit_price: Decimal,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdatePurchaseStatusRequest {
    #[validate(custom(function = "validate_status"))]
    pub status: String,
}

fn validate_status_option(val: &String) -> Result<(), validator::ValidationError> {
    validate_status(val)
}

fn validate_status(val: &str) -> Result<(), validator::ValidationError> {
    match val {
        "pending" | "completed" | "cancelled" => Ok(()),
        _ => Err(validator::ValidationError::new("invalid_purchase_status")),
    }
}

fn validate_quantity(val: i32) -> Result<(), validator::ValidationError> {
    if val <= 0 {
        return Err(validator::ValidationError::new("quantity_must_be_positive"));
    }
    Ok(())
}

fn validate_price(val: &Decimal) -> Result<(), validator::ValidationError> {
    if *val < Decimal::ZERO {
        return Err(validator::ValidationError::new("price_cannot_be_negative"));
    }
    Ok(())
}

fn validate_items(val: &Vec<PurchaseOrderItemRequest>) -> Result<(), validator::ValidationError> {
    if val.is_empty() {
        return Err(validator::ValidationError::new("items_cannot_be_empty"));
    }
    Ok(())
}

#[derive(Debug, Serialize, Clone)]
pub struct PurchaseOrderItemResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub product_sku: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub subtotal: Decimal,
}

#[derive(Debug, Serialize, Clone)]
pub struct PurchaseOrderResponse {
    pub id: Uuid,
    pub store_id: Uuid,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    pub invoice_number: String,
    pub total_amount: Decimal,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub items: Vec<PurchaseOrderItemResponse>,
}
