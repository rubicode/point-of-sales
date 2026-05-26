use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;
use chrono::NaiveDate;
use crate::modules::expenses::models::Expense;

pub struct ExpenseRepository;

impl ExpenseRepository {
    pub async fn create(
        pool: &PgPool,
        store_id: Uuid,
        category: &str,
        amount: Decimal,
        description: Option<&str>,
        expense_date: NaiveDate,
    ) -> Result<Expense, sqlx::Error> {
        sqlx::query_as::<_, Expense>(
            "INSERT INTO expenses (store_id, category, amount, description, expense_date) \
             VALUES ($1, $2, $3, $4, $5) \
             RETURNING id, store_id, category, amount, description, expense_date, created_at, updated_at"
        )
        .bind(store_id)
        .bind(category)
        .bind(amount)
        .bind(description)
        .bind(expense_date)
        .fetch_one(pool)
        .await
    }

    pub async fn get_by_id(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Expense>, sqlx::Error> {
        sqlx::query_as::<_, Expense>(
            "SELECT id, store_id, category, amount, description, expense_date, created_at, updated_at \
             FROM expenses \
             WHERE id = $1 AND store_id = $2"
        )
        .bind(id)
        .bind(store_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        offset: i64,
        limit: i64,
        category: Option<&str>,
        start_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
        search: Option<&str>,
    ) -> Result<(Vec<Expense>, i64), sqlx::Error> {
        let search_pattern = search.map(|s| format!("%{}%", s));

        let items = sqlx::query_as::<_, Expense>(
            "SELECT id, store_id, category, amount, description, expense_date, created_at, updated_at \
             FROM expenses \
             WHERE store_id = $1 \
               AND ($2::varchar IS NULL OR category = $2) \
               AND ($3::date IS NULL OR expense_date >= $3) \
               AND ($4::date IS NULL OR expense_date <= $4) \
               AND ($5::varchar IS NULL OR description ILIKE $5) \
             ORDER BY expense_date DESC, created_at DESC \
             LIMIT $6 OFFSET $7"
        )
        .bind(store_id)
        .bind(category)
        .bind(start_date)
        .bind(end_date)
        .bind(search_pattern.as_ref())
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

        let count_row: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM expenses \
             WHERE store_id = $1 \
               AND ($2::varchar IS NULL OR category = $2) \
               AND ($3::date IS NULL OR expense_date >= $3) \
               AND ($4::date IS NULL OR expense_date <= $4) \
               AND ($5::varchar IS NULL OR description ILIKE $5)"
        )
        .bind(store_id)
        .bind(category)
        .bind(start_date)
        .bind(end_date)
        .bind(search_pattern.as_ref())
        .fetch_one(pool)
        .await?;

        Ok((items, count_row.0))
    }

    pub async fn update(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
        category: &str,
        amount: Decimal,
        description: Option<&str>,
        expense_date: NaiveDate,
    ) -> Result<Expense, sqlx::Error> {
        sqlx::query_as::<_, Expense>(
            "UPDATE expenses \
             SET category = $1, amount = $2, description = $3, expense_date = $4, updated_at = CURRENT_TIMESTAMP \
             WHERE id = $5 AND store_id = $6 \
             RETURNING id, store_id, category, amount, description, expense_date, created_at, updated_at"
        )
        .bind(category)
        .bind(amount)
        .bind(description)
        .bind(expense_date)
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
            "DELETE FROM expenses WHERE id = $1 AND store_id = $2"
        )
        .bind(id)
        .bind(store_id)
        .execute(pool)
        .await?;
        Ok(())
    }
}
