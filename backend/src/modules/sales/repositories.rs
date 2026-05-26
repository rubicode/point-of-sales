use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;
use rust_decimal::Decimal;
use crate::modules::sales::models::{Sale, SaleItem, SaleItemWithProduct, SaleWithCashier};

pub struct SalesRepository;

impl SalesRepository {
    pub async fn create_sale(
        tx: &mut Transaction<'_, Postgres>,
        store_id: Uuid,
        cashier_id: Uuid,
        invoice_number: &str,
        subtotal: Decimal,
        discount_amount: Decimal,
        grand_total: Decimal,
        payment_amount: Decimal,
        change_amount: Decimal,
    ) -> Result<Sale, sqlx::Error> {
        sqlx::query_as::<_, Sale>(
            "INSERT INTO sales (store_id, cashier_id, invoice_number, subtotal, discount_amount, grand_total, payment_amount, change_amount) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             RETURNING id, store_id, cashier_id, invoice_number, subtotal, discount_amount, grand_total, payment_amount, change_amount, created_at"
        )
        .bind(store_id)
        .bind(cashier_id)
        .bind(invoice_number)
        .bind(subtotal)
        .bind(discount_amount)
        .bind(grand_total)
        .bind(payment_amount)
        .bind(change_amount)
        .fetch_one(&mut **tx)
        .await
    }

    pub async fn create_sale_item(
        tx: &mut Transaction<'_, Postgres>,
        store_id: Uuid,
        sale_id: Uuid,
        product_id: Uuid,
        quantity: i32,
        unit_price: Decimal,
        subtotal: Decimal,
    ) -> Result<SaleItem, sqlx::Error> {
        sqlx::query_as::<_, SaleItem>(
            "INSERT INTO sale_items (store_id, sale_id, product_id, quantity, unit_price, subtotal) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             RETURNING id, store_id, sale_id, product_id, quantity, unit_price, subtotal, created_at"
        )
        .bind(store_id)
        .bind(sale_id)
        .bind(product_id)
        .bind(quantity)
        .bind(unit_price)
        .bind(subtotal)
        .fetch_one(&mut **tx)
        .await
    }

    pub async fn get_today_invoice_count(
        tx: &mut Transaction<'_, Postgres>,
        store_id: Uuid,
    ) -> Result<i64, sqlx::Error> {
        let row: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sales \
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
    ) -> Result<Option<SaleWithCashier>, sqlx::Error> {
        sqlx::query_as::<_, SaleWithCashier>(
            "SELECT s.id, s.store_id, s.cashier_id, u.name as cashier_name, s.invoice_number, \
                    s.subtotal, s.discount_amount, s.grand_total, s.payment_amount, s.change_amount, s.created_at \
             FROM sales s \
             INNER JOIN users u ON s.cashier_id = u.id \
             WHERE s.id = $1 AND s.store_id = $2"
        )
        .bind(id)
        .bind(store_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn get_sale_items(
        pool: &PgPool,
        store_id: Uuid,
        sale_id: Uuid,
    ) -> Result<Vec<SaleItemWithProduct>, sqlx::Error> {
        sqlx::query_as::<_, SaleItemWithProduct>(
            "SELECT si.id, si.store_id, si.sale_id, si.product_id, p.name as product_name, p.sku as product_sku, \
                    si.quantity, si.unit_price, si.subtotal, si.created_at \
             FROM sale_items si \
             INNER JOIN products p ON si.product_id = p.id \
             WHERE si.sale_id = $1 AND si.store_id = $2 \
             ORDER BY p.name ASC"
        )
        .bind(sale_id)
        .bind(store_id)
        .fetch_all(pool)
        .await
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        offset: i64,
        limit: i64,
        search: Option<&str>,
    ) -> Result<(Vec<SaleWithCashier>, i64), sqlx::Error> {
        let (items, total) = if let Some(q) = search {
            let search_pattern = format!("%{}%", q);
            
            let items = sqlx::query_as::<_, SaleWithCashier>(
                "SELECT s.id, s.store_id, s.cashier_id, u.name as cashier_name, s.invoice_number, \
                        s.subtotal, s.discount_amount, s.grand_total, s.payment_amount, s.change_amount, s.created_at \
                 FROM sales s \
                 INNER JOIN users u ON s.cashier_id = u.id \
                 WHERE s.store_id = $1 AND (s.invoice_number ILIKE $2 OR u.name ILIKE $2) \
                 ORDER BY s.created_at DESC \
                 LIMIT $3 OFFSET $4"
            )
            .bind(store_id)
            .bind(&search_pattern)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await?;

            let total_row: (i64,) = sqlx::query_as(
                "SELECT COUNT(*) FROM sales s \
                 INNER JOIN users u ON s.cashier_id = u.id \
                 WHERE s.store_id = $1 AND (s.invoice_number ILIKE $2 OR u.name ILIKE $2)"
            )
            .bind(store_id)
            .bind(&search_pattern)
            .fetch_one(pool)
            .await?;

            (items, total_row.0)
        } else {
            let items = sqlx::query_as::<_, SaleWithCashier>(
                "SELECT s.id, s.store_id, s.cashier_id, u.name as cashier_name, s.invoice_number, \
                        s.subtotal, s.discount_amount, s.grand_total, s.payment_amount, s.change_amount, s.created_at \
                 FROM sales s \
                 INNER JOIN users u ON s.cashier_id = u.id \
                 WHERE s.store_id = $1 \
                 ORDER BY s.created_at DESC \
                 LIMIT $2 OFFSET $3"
            )
            .bind(store_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await?;

            let total_row: (i64,) = sqlx::query_as(
                "SELECT COUNT(*) FROM sales WHERE store_id = $1"
            )
            .bind(store_id)
            .fetch_one(pool)
            .await?;

            (items, total_row.0)
        };

        Ok((items, total))
    }
}
