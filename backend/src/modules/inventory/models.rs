use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct StockMovement {
    pub id: Uuid,
    pub store_id: Uuid,
    pub product_id: Uuid,
    pub reference_type: String,
    pub reference_id: Option<Uuid>,
    pub quantity: i32,
    pub movement_type: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct StockMovementWithRelations {
    pub id: Uuid,
    pub store_id: Uuid,
    pub product_id: Uuid,
    pub product_name: Option<String>,
    pub product_sku: Option<String>,
    pub reference_type: String,
    pub reference_id: Option<Uuid>,
    pub quantity: i32,
    pub movement_type: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}
