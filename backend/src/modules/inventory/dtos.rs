use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct StockAdjustmentRequest {
    pub product_id: Uuid,
    
    #[validate(custom(function = "validate_quantity"))]
    pub quantity: i32,

    #[validate(custom(function = "validate_movement_type"))]
    pub movement_type: String, // 'IN', 'OUT', 'ADJUSTMENT'

    pub description: Option<String>,
}

fn validate_movement_type(val: &str) -> Result<(), validator::ValidationError> {
    match val {
        "IN" | "OUT" | "ADJUSTMENT" => Ok(()),
        _ => Err(validator::ValidationError::new("invalid_movement_type")),
    }
}

fn validate_quantity(val: i32) -> Result<(), validator::ValidationError> {
    if val == 0 {
        return Err(validator::ValidationError::new("quantity_cannot_be_zero"));
    }
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct StockMovementResponse {
    pub id: Uuid,
    pub store_id: Uuid,
    pub product_id: Uuid,
    pub product_name: Option<String>,
    pub product_sku: Option<String>,
    pub reference_type: String, // 'sale', 'purchase', 'adjustment', 'initial'
    pub reference_id: Option<Uuid>,
    pub quantity: i32,
    pub movement_type: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}
