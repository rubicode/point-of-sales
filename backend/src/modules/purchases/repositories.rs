use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;
use rust_decimal::Decimal;
use crate::modules::purchases::models::{Purchase, PurchaseItem, PurchaseItemWithProduct, PurchaseWithSupplier};

pub struct PurchasesRepository;

impl PurchasesRepository {
    pub async fn create_purchase(
        tx: &mut Transaction<'_, Postgres>,
        store_id: Uuid,
        supplier_id: Uuid,
        invoice_number: &str,
        total_amount: Decimal,
        status: &str,
    ) -> Result<Purchase, sqlx::Error> {
        sqlx::query_as::<_, Purchase>(
            "INSERT INTO purchases (store_id, supplier_id, invoice_number, total_amount, status) \
             VALUES ($1, $2, $3, $4, $5) \
             RETURNING id, store_id, supplier_id, invoice_number, total_amount, status, created_at, updated_at"
        )
        .bind(store_id)
        .bind(supplier_id)
        .bind(invoice_number)
        .bind(total_amount)
        .bind(status)
        .fetch_one(&mut **tx)
        .await
    }

    pub async fn create_purchase_item(
        tx: &mut Transaction<'_, Postgres>,
        store_id: Uuid,
        purchase_id: Uuid,
        product_id: Uuid,
        quantity: i32,
        unit_price: Decimal,
        subtotal: Decimal,
    ) -> Result<PurchaseItem, sqlx::Error> {
        sqlx::query_as::<_, PurchaseItem>(
            "INSERT INTO purchase_items (store_id, purchase_id, product_id, quantity, unit_price, subtotal) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             RETURNING id, store_id, purchase_id, product_id, quantity, unit_price, subtotal, created_at"
        )
        .bind(store_id)
        .bind(purchase_id)
        .bind(product_id)
        .bind(quantity)
        .bind(unit_price)
        .bind(subtotal)
        .fetch_one(&mut **tx)
        .await
    }

    pub async fn get_today_purchase_count(
        tx: &mut Transaction<'_, Postgres>,
        store_id: Uuid,
    ) -> Result<i64, sqlx::Error> {
        let row: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM purchases \
             WHERE store_id = $1 AND created_at >= CURRENT_DATE"
        )
        .bind(store_id)
        .fetch_one(&mut **tx)
        .await?;
        Ok(row.0)
    }

    pub async fn get_by_id(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<Option<PurchaseWithSupplier>, sqlx::Error> {
        sqlx::query_as::<_, PurchaseWithSupplier>(
            "SELECT p.id, p.store_id, p.supplier_id, s.name as supplier_name, p.invoice_number, \
                    p.total_amount, p.status, p.created_at, p.updated_at \
             FROM purchases p \
             INNER JOIN suppliers s ON p.supplier_id = s.id \
             WHERE p.id = $1 AND p.store_id = $2"
        )
        .bind(id)
        .bind(store_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn get_items(
        pool: &PgPool,
        store_id: Uuid,
        purchase_id: Uuid,
    ) -> Result<Vec<PurchaseItemWithProduct>, sqlx::Error> {
        sqlx::query_as::<_, PurchaseItemWithProduct>(
            "SELECT pi.id, pi.store_id, pi.purchase_id, pi.product_id, prod.name as product_name, prod.sku as product_sku, \
                    pi.quantity, pi.unit_price, pi.subtotal, pi.created_at \
             FROM purchase_items pi \
             INNER JOIN products prod ON pi.product_id = prod.id \
             WHERE pi.purchase_id = $1 AND pi.store_id = $2 \
             ORDER BY prod.name ASC"
        )
        .bind(purchase_id)
        .bind(store_id)
        .fetch_all(pool)
        .await
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        offset: i64,
        limit: i64,
        status: Option<&str>,
        supplier_id: Option<Uuid>,
        search: Option<&str>,
    ) -> Result<(Vec<PurchaseWithSupplier>, i64), sqlx::Error> {
        let search_pattern = search.map(|s| format!("%{}%", s));

        let items = sqlx::query_as::<_, PurchaseWithSupplier>(
            "SELECT p.id, p.store_id, p.supplier_id, s.name as supplier_name, p.invoice_number, \
                    p.total_amount, p.status, p.created_at, p.updated_at \
             FROM purchases p \
             INNER JOIN suppliers s ON p.supplier_id = s.id \
             WHERE p.store_id = $1 \
               AND ($2::varchar IS NULL OR p.status = $2) \
               AND ($3::uuid IS NULL OR p.supplier_id = $3) \
               AND ($4::varchar IS NULL OR p.invoice_number ILIKE $4 OR s.name ILIKE $4) \
             ORDER BY p.created_at DESC \
             LIMIT $5 OFFSET $6"
        )
        .bind(store_id)
        .bind(status)
        .bind(supplier_id)
        .bind(search_pattern.as_ref())
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

        let count_row: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM purchases p \
             INNER JOIN suppliers s ON p.supplier_id = s.id \
             WHERE p.store_id = $1 \
               AND ($2::varchar IS NULL OR p.status = $2) \
               AND ($3::uuid IS NULL OR p.supplier_id = $3) \
               AND ($4::varchar IS NULL OR p.invoice_number ILIKE $4 OR s.name ILIKE $4)"
        )
        .bind(store_id)
        .bind(status)
        .bind(supplier_id)
        .bind(search_pattern.as_ref())
        .fetch_one(pool)
        .await?;

        Ok((items, count_row.0))
    }

    pub async fn update_status(
        tx: &mut Transaction<'_, Postgres>,
        store_id: Uuid,
        id: Uuid,
        status: &str,
    ) -> Result<Purchase, sqlx::Error> {
        sqlx::query_as::<_, Purchase>(
            "UPDATE purchases \
             SET status = $1, updated_at = CURRENT_TIMESTAMP \
             WHERE id = $2 AND store_id = $3 \
             RETURNING id, store_id, supplier_id, invoice_number, total_amount, status, created_at, updated_at"
        )
        .bind(status)
        .bind(id)
        .bind(store_id)
        .fetch_one(&mut **tx)
        .await
    }
}
