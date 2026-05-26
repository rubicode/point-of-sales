use sqlx::PgPool;
use uuid::Uuid;
use crate::modules::categories::models::Category;

pub struct CategoryRepository;

impl CategoryRepository {
    pub async fn create(
        pool: &PgPool,
        store_id: Uuid,
        name: &str,
        description: Option<&str>,
    ) -> Result<Category, sqlx::Error> {
        sqlx::query_as::<_, Category>(
            "INSERT INTO categories (store_id, name, description) \
             VALUES ($1, $2, $3) \
             RETURNING id, store_id, name, description, created_at, updated_at, deleted_at"
        )
        .bind(store_id)
        .bind(name)
        .bind(description)
        .fetch_one(pool)
        .await
    }

    pub async fn get_by_id(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Category>, sqlx::Error> {
        sqlx::query_as::<_, Category>(
            "SELECT id, store_id, name, description, created_at, updated_at, deleted_at \
             FROM categories \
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
    ) -> Result<Option<Category>, sqlx::Error> {
        sqlx::query_as::<_, Category>(
            "SELECT id, store_id, name, description, created_at, updated_at, deleted_at \
             FROM categories \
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
    ) -> Result<(Vec<Category>, i64), sqlx::Error> {
        let (items, total) = if let Some(q) = search {
            let search_pattern = format!("%{}%", q);
            
            let items = sqlx::query_as::<_, Category>(
                "SELECT id, store_id, name, description, created_at, updated_at, deleted_at \
                 FROM categories \
                 WHERE store_id = $1 AND deleted_at IS NULL AND (name ILIKE $2 OR description ILIKE $2) \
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
                "SELECT COUNT(*) FROM categories \
                 WHERE store_id = $1 AND deleted_at IS NULL AND (name ILIKE $2 OR description ILIKE $2)"
            )
            .bind(store_id)
            .bind(&search_pattern)
            .fetch_one(pool)
            .await?;

            (items, total_row.0)
        } else {
            let items = sqlx::query_as::<_, Category>(
                "SELECT id, store_id, name, description, created_at, updated_at, deleted_at \
                 FROM categories \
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
                "SELECT COUNT(*) FROM categories WHERE store_id = $1 AND deleted_at IS NULL"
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
        description: Option<&str>,
    ) -> Result<Category, sqlx::Error> {
        sqlx::query_as::<_, Category>(
            "UPDATE categories \
             SET name = $1, description = $2, updated_at = CURRENT_TIMESTAMP \
             WHERE id = $3 AND store_id = $4 AND deleted_at IS NULL \
             RETURNING id, store_id, name, description, created_at, updated_at, deleted_at"
        )
        .bind(name)
        .bind(description)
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
            "UPDATE categories SET deleted_at = CURRENT_TIMESTAMP \
             WHERE id = $1 AND store_id = $2 AND deleted_at IS NULL"
        )
        .bind(id)
        .bind(store_id)
        .execute(pool)
        .await?;
        Ok(())
    }
}
