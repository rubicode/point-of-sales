use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;
use crate::modules::inventory::models::{StockMovement, StockMovementWithRelations};

pub struct InventoryRepository;

impl InventoryRepository {
    pub async fn create_movement(
        tx: &mut Transaction<'_, Postgres>,
        store_id: Uuid,
        product_id: Uuid,
        reference_type: &str,
        reference_id: Option<Uuid>,
        quantity: i32,
        movement_type: &str,
        description: Option<&str>,
    ) -> Result<StockMovement, sqlx::Error> {
        sqlx::query_as::<_, StockMovement>(
            "INSERT INTO stock_movements (store_id, product_id, reference_type, reference_id, quantity, movement_type, description) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             RETURNING id, store_id, product_id, reference_type, reference_id, quantity, movement_type, description, created_at"
        )
        .bind(store_id)
        .bind(product_id)
        .bind(reference_type)
        .bind(reference_id)
        .bind(quantity)
        .bind(movement_type)
        .bind(description)
        .fetch_one(&mut **tx)
        .await
    }

    pub async fn update_product_stock(
        tx: &mut Transaction<'_, Postgres>,
        store_id: Uuid,
        product_id: Uuid,
        qty_change: i32,
    ) -> Result<Option<i32>, sqlx::Error> {
        // Enforce stock cannot be negative at SQL update level
        let row: Option<(i32,)> = sqlx::query_as(
            "UPDATE products \
             SET stock = stock + $1, updated_at = CURRENT_TIMESTAMP \
             WHERE id = $2 AND store_id = $3 AND (stock + $1) >= 0 \
             RETURNING stock"
        )
        .bind(qty_change)
        .bind(product_id)
        .bind(store_id)
        .fetch_optional(&mut **tx)
        .await?;

        Ok(row.map(|r| r.0))
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        offset: i64,
        limit: i64,
        product_id: Option<Uuid>,
    ) -> Result<(Vec<StockMovementWithRelations>, i64), sqlx::Error> {
        let items = sqlx::query_as::<_, StockMovementWithRelations>(
            "SELECT m.id, m.store_id, m.product_id, p.name as product_name, p.sku as product_sku, \
                    m.reference_type, m.reference_id, m.quantity, m.movement_type, m.description, m.created_at \
             FROM stock_movements m \
             INNER JOIN products p ON m.product_id = p.id \
             WHERE m.store_id = $1 AND ($2::uuid IS NULL OR m.product_id = $2) \
             ORDER BY m.created_at DESC \
             LIMIT $3 OFFSET $4"
        )
        .bind(store_id)
        .bind(product_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

        let total_row: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) \
             FROM stock_movements m \
             WHERE m.store_id = $1 AND ($2::uuid IS NULL OR m.product_id = $2)"
        )
        .bind(store_id)
        .bind(product_id)
        .fetch_one(pool)
        .await?;

        Ok((items, total_row.0))
    }
}
