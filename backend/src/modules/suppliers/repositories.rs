use sqlx::PgPool;
use uuid::Uuid;
use crate::modules::suppliers::models::Supplier;

pub struct SupplierRepository;

impl SupplierRepository {
    pub async fn create(
        pool: &PgPool,
        store_id: Uuid,
        name: &str,
        contact_name: Option<&str>,
        phone: Option<&str>,
        email: Option<&str>,
        address: Option<&str>,
    ) -> Result<Supplier, sqlx::Error> {
        sqlx::query_as::<_, Supplier>(
            "INSERT INTO suppliers (store_id, name, contact_name, phone, email, address) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             RETURNING id, store_id, name, contact_name, phone, email, address, created_at, updated_at, deleted_at"
        )
        .bind(store_id)
        .bind(name)
        .bind(contact_name)
        .bind(phone)
        .bind(email)
        .bind(address)
        .fetch_one(pool)
        .await
    }

    pub async fn get_by_id(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Supplier>, sqlx::Error> {
        sqlx::query_as::<_, Supplier>(
            "SELECT id, store_id, name, contact_name, phone, email, address, created_at, updated_at, deleted_at \
             FROM suppliers \
             WHERE id = $1 AND store_id = $2 AND deleted_at IS NULL"
        )
        .bind(id)
        .bind(store_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn get_by_name(
        pool: &PgPool,
        store_id: Uuid,
        name: &str,
    ) -> Result<Option<Supplier>, sqlx::Error> {
        sqlx::query_as::<_, Supplier>(
            "SELECT id, store_id, name, contact_name, phone, email, address, created_at, updated_at, deleted_at \
             FROM suppliers \
             WHERE store_id = $1 AND name = $2 AND deleted_at IS NULL"
        )
        .bind(store_id)
        .bind(name)
        .fetch_optional(pool)
        .await
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        offset: i64,
        limit: i64,
        search: Option<&str>,
    ) -> Result<(Vec<Supplier>, i64), sqlx::Error> {
        let (items, total) = if let Some(q) = search {
            let search_pattern = format!("%{}%", q);
            
            let items = sqlx::query_as::<_, Supplier>(
                "SELECT id, store_id, name, contact_name, phone, email, address, created_at, updated_at, deleted_at \
                 FROM suppliers \
                 WHERE store_id = $1 AND deleted_at IS NULL AND (name ILIKE $2 OR contact_name ILIKE $2 OR email ILIKE $2) \
                 ORDER BY name ASC \
                 LIMIT $3 OFFSET $4"
            )
            .bind(store_id)
            .bind(&search_pattern)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await?;

            let total_row: (i64,) = sqlx::query_as(
                "SELECT COUNT(*) FROM suppliers \
                 WHERE store_id = $1 AND deleted_at IS NULL AND (name ILIKE $2 OR contact_name ILIKE $2 OR email ILIKE $2)"
            )
            .bind(store_id)
            .bind(&search_pattern)
            .fetch_one(pool)
            .await?;

            (items, total_row.0)
        } else {
            let items = sqlx::query_as::<_, Supplier>(
                "SELECT id, store_id, name, contact_name, phone, email, address, created_at, updated_at, deleted_at \
                 FROM suppliers \
                 WHERE store_id = $1 AND deleted_at IS NULL \
                 ORDER BY name ASC \
                 LIMIT $2 OFFSET $3"
            )
            .bind(store_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(pool)
            .await?;

            let total_row: (i64,) = sqlx::query_as(
                "SELECT COUNT(*) FROM suppliers WHERE store_id = $1 AND deleted_at IS NULL"
            )
            .bind(store_id)
            .fetch_one(pool)
            .await?;

            (items, total_row.0)
        };

        Ok((items, total))
    }

    pub async fn update(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
        name: &str,
        contact_name: Option<&str>,
        phone: Option<&str>,
        email: Option<&str>,
        address: Option<&str>,
    ) -> Result<Supplier, sqlx::Error> {
        sqlx::query_as::<_, Supplier>(
            "UPDATE suppliers \
             SET name = $1, contact_name = $2, phone = $3, email = $4, address = $5, updated_at = CURRENT_TIMESTAMP \
             WHERE id = $6 AND store_id = $7 AND deleted_at IS NULL \
             RETURNING id, store_id, name, contact_name, phone, email, address, created_at, updated_at, deleted_at"
        )
        .bind(name)
        .bind(contact_name)
        .bind(phone)
        .bind(email)
        .bind(address)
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
            "UPDATE suppliers SET deleted_at = CURRENT_TIMESTAMP \
             WHERE id = $1 AND store_id = $2 AND deleted_at IS NULL"
        )
        .bind(id)
        .bind(store_id)
        .execute(pool)
        .await?;
        Ok(())
    }
}
