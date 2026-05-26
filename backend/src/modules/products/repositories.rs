use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;
use crate::modules::products::models::{Product, ProductWithRelations};

pub struct ProductRepository;

impl ProductRepository {
    pub async fn create(
        pool: &PgPool,
        store_id: Uuid,
        category_id: Option<Uuid>,
        supplier_id: Option<Uuid>,
        sku: &str,
        barcode: Option<&str>,
        name: &str,
        description: Option<&str>,
        purchase_price: Decimal,
        selling_price: Decimal,
        min_stock: i32,
        is_active: bool,
    ) -> Result<Product, sqlx::Error> {
        sqlx::query_as::<_, Product>(
            "INSERT INTO products (store_id, category_id, supplier_id, sku, barcode, name, description, purchase_price, selling_price, min_stock, is_active) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
             RETURNING id, store_id, category_id, supplier_id, sku, barcode, name, description, purchase_price, selling_price, stock, min_stock, is_active, created_at, updated_at, deleted_at"
        )
        .bind(store_id)
        .bind(category_id)
        .bind(supplier_id)
        .bind(sku)
        .bind(barcode)
        .bind(name)
        .bind(description)
        .bind(purchase_price)
        .bind(selling_price)
        .bind(min_stock)
        .bind(is_active)
        .fetch_one(pool)
        .await
    }

    pub async fn get_by_id(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<Option<ProductWithRelations>, sqlx::Error> {
        sqlx::query_as::<_, ProductWithRelations>(
            "SELECT p.id, p.store_id, p.category_id, c.name as category_name, \
                    p.supplier_id, s.name as supplier_name, p.sku, p.barcode, \
                    p.name, p.description, p.purchase_price, p.selling_price, \
                    p.stock, p.min_stock, p.is_active, p.created_at, p.updated_at, p.deleted_at \
             FROM products p \
             LEFT JOIN categories c ON p.category_id = c.id \
             LEFT JOIN suppliers s ON p.supplier_id = s.id \
             WHERE p.id = $1 AND p.store_id = $2 AND p.deleted_at IS NULL"
        )
        .bind(id)
        .bind(store_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn get_by_sku(
        pool: &PgPool,
        store_id: Uuid,
        sku: &str,
    ) -> Result<Option<Product>, sqlx::Error> {
        sqlx::query_as::<_, Product>(
            "SELECT id, store_id, category_id, supplier_id, sku, barcode, name, description, purchase_price, selling_price, stock, min_stock, is_active, created_at, updated_at, deleted_at \
             FROM products \
             WHERE store_id = $1 AND sku = $2 AND deleted_at IS NULL"
        )
        .bind(store_id)
        .bind(sku)
        .fetch_optional(pool)
        .await
    }

    pub async fn get_by_barcode(
        pool: &PgPool,
        store_id: Uuid,
        barcode: &str,
    ) -> Result<Option<Product>, sqlx::Error> {
        sqlx::query_as::<_, Product>(
            "SELECT id, store_id, category_id, supplier_id, sku, barcode, name, description, purchase_price, selling_price, stock, min_stock, is_active, created_at, updated_at, deleted_at \
             FROM products \
             WHERE store_id = $1 AND barcode = $2 AND deleted_at IS NULL"
        )
        .bind(store_id)
        .bind(barcode)
        .fetch_optional(pool)
        .await
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        offset: i64,
        limit: i64,
        category_id: Option<Uuid>,
        supplier_id: Option<Uuid>,
        search: Option<&str>,
    ) -> Result<(Vec<ProductWithRelations>, i64), sqlx::Error> {
        let search_pattern = search.map(|s| format!("%{}%", s));

        let items = sqlx::query_as::<_, ProductWithRelations>(
            "SELECT p.id, p.store_id, p.category_id, c.name as category_name, \
                    p.supplier_id, s.name as supplier_name, p.sku, p.barcode, \
                    p.name, p.description, p.purchase_price, p.selling_price, \
                    p.stock, p.min_stock, p.is_active, p.created_at, p.updated_at, p.deleted_at \
             FROM products p \
             LEFT JOIN categories c ON p.category_id = c.id \
             LEFT JOIN suppliers s ON p.supplier_id = s.id \
             WHERE p.store_id = $1 AND p.deleted_at IS NULL \
               AND ($2::uuid IS NULL OR p.category_id = $2) \
               AND ($3::uuid IS NULL OR p.supplier_id = $3) \
               AND ($4::varchar IS NULL OR p.name ILIKE $4 OR p.sku ILIKE $4 OR p.barcode ILIKE $4 OR p.description ILIKE $4) \
             ORDER BY p.name ASC \
             LIMIT $5 OFFSET $6"
        )
        .bind(store_id)
        .bind(category_id)
        .bind(supplier_id)
        .bind(search_pattern.as_ref())
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

        let count_row: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM products p \
             WHERE p.store_id = $1 AND p.deleted_at IS NULL \
               AND ($2::uuid IS NULL OR p.category_id = $2) \
               AND ($3::uuid IS NULL OR p.supplier_id = $3) \
               AND ($4::varchar IS NULL OR p.name ILIKE $4 OR p.sku ILIKE $4 OR p.barcode ILIKE $4 OR p.description ILIKE $4)"
        )
        .bind(store_id)
        .bind(category_id)
        .bind(supplier_id)
        .bind(search_pattern.as_ref())
        .fetch_one(pool)
        .await?;

        Ok((items, count_row.0))
    }

    pub async fn update(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
        category_id: Option<Uuid>,
        supplier_id: Option<Uuid>,
        sku: &str,
        barcode: Option<&str>,
        name: &str,
        description: Option<&str>,
        purchase_price: Decimal,
        selling_price: Decimal,
        min_stock: i32,
        is_active: bool,
    ) -> Result<Product, sqlx::Error> {
        sqlx::query_as::<_, Product>(
            "UPDATE products \
             SET category_id = $1, supplier_id = $2, sku = $3, barcode = $4, name = $5, description = $6, \
                 purchase_price = $7, selling_price = $8, min_stock = $9, is_active = $10, updated_at = CURRENT_TIMESTAMP \
             WHERE id = $11 AND store_id = $12 AND deleted_at IS NULL \
             RETURNING id, store_id, category_id, supplier_id, sku, barcode, name, description, purchase_price, selling_price, stock, min_stock, is_active, created_at, updated_at, deleted_at"
        )
        .bind(category_id)
        .bind(supplier_id)
        .bind(sku)
        .bind(barcode)
        .bind(name)
        .bind(description)
        .bind(purchase_price)
        .bind(selling_price)
        .bind(min_stock)
        .bind(is_active)
        .bind(id)
        .bind(store_id)
        .fetch_one(pool)
        .await
    }

    pub async fn delete(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE products SET deleted_at = CURRENT_TIMESTAMP \
             WHERE id = $1 AND store_id = $2 AND deleted_at IS NULL"
        )
        .bind(id)
        .bind(store_id)
        .execute(pool)
        .await?;
        Ok(())
    }
}
