use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use crate::common::pagination::{PageQuery, PageResult};
use crate::modules::inventory::dtos::{StockAdjustmentRequest, StockMovementResponse};
use crate::modules::inventory::repositories::InventoryRepository;
use crate::modules::inventory::models::StockMovementWithRelations;
use crate::modules::products::repositories::ProductRepository;

pub struct InventoryService;

impl InventoryService {
    pub async fn adjust_stock(
        pool: &PgPool,
        store_id: Uuid,
        req: StockAdjustmentRequest,
    ) -> Result<StockMovementResponse, AppError> {
        // Validate request values based on movement type
        let qty_change = match req.movement_type.as_str() {
            "IN" => {
                if req.quantity <= 0 {
                    return Err(AppError::Validation("Quantity for IN movement must be greater than zero".to_string()));
                }
                req.quantity
            }
            "OUT" => {
                if req.quantity <= 0 {
                    return Err(AppError::Validation("Quantity for OUT movement must be greater than zero".to_string()));
                }
                -req.quantity
            }
            "ADJUSTMENT" => {
                req.quantity
            }
            _ => {
                return Err(AppError::Validation("Invalid movement type".to_string()));
            }
        };

        // 1. Start database transaction
        let mut tx = pool.begin().await?;

        // 2. Perform atomic stock update and check for negative stock
        let update_result = InventoryRepository::update_product_stock(
            &mut tx,
            store_id,
            req.product_id,
            qty_change,
        )
        .await;

        match update_result {
            Ok(Some(_new_stock)) => {
                // Success! Let's log the movement in stock_movements
                let movement = InventoryRepository::create_movement(
                    &mut tx,
                    store_id,
                    req.product_id,
                    "adjustment",
                    None,
                    qty_change,
                    &req.movement_type,
                    req.description.as_deref(),
                )
                .await?;

                // Commit transaction
                tx.commit().await?;

                // Return mapped response with product names
                // Fetch product details for the name/sku context
                let prod = ProductRepository::get_by_id(pool, store_id, req.product_id)
                    .await?
                    .ok_or_else(|| AppError::NotFound("Product not found".to_string()))?;

                Ok(StockMovementResponse {
                    id: movement.id,
                    store_id: movement.store_id,
                    product_id: movement.product_id,
                    product_name: Some(prod.name),
                    product_sku: Some(prod.sku),
                    reference_type: movement.reference_type,
                    reference_id: movement.reference_id,
                    quantity: movement.quantity,
                    movement_type: movement.movement_type,
                    description: movement.description,
                    created_at: movement.created_at,
                })
            }
            Ok(None) => {
                // No rows updated. Rollback transaction.
                tx.rollback().await?;

                // Check if product exists to determine the specific error
                let prod = ProductRepository::get_by_id(pool, store_id, req.product_id).await?;
                if prod.is_none() {
                    Err(AppError::NotFound(format!("Product with ID '{}' not found", req.product_id)))
                } else {
                    Err(AppError::Conflict("Operation rejected: would cause negative stock".to_string()))
                }
            }
            Err(e) => {
                tx.rollback().await?;
                Err(AppError::Database(e))
            }
        }
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        query: PageQuery,
        product_id: Option<Uuid>,
    ) -> Result<PageResult<StockMovementResponse>, AppError> {
        let offset = query.offset();
        let limit = query.limit();
        let (items, total) = InventoryRepository::list(
            pool,
            store_id,
            offset,
            limit,
            product_id,
        )
        .await?;
        
        let responses = items.into_iter().map(to_response).collect();
        Ok(PageResult::new(responses, total, query.page(), limit))
    }
}

fn to_response(movement: StockMovementWithRelations) -> StockMovementResponse {
    StockMovementResponse {
        id: movement.id,
        store_id: movement.store_id,
        product_id: movement.product_id,
        product_name: movement.product_name,
        product_sku: movement.product_sku,
        reference_type: movement.reference_type,
        reference_id: movement.reference_id,
        quantity: movement.quantity,
        movement_type: movement.movement_type,
        description: movement.description,
        created_at: movement.created_at,
    }
}
