use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::modules::auth::models::{User, RefreshToken};

pub struct AuthRepository;

impl AuthRepository {
    pub async fn create_store(
        tx: &mut Transaction<'_, Postgres>,
        name: &str,
    ) -> Result<Uuid, sqlx::Error> {
        let row: (Uuid,) = sqlx::query_as(
            "INSERT INTO stores (name) VALUES ($1) RETURNING id"
        )
        .bind(name)
        .fetch_one(&mut **tx)
        .await?;
        Ok(row.0)
    }

    pub async fn create_user(
        tx: &mut Transaction<'_, Postgres>,
        store_id: Uuid,
        name: &str,
        email: &str,
        password_hash: &str,
        role: &str,
    ) -> Result<Uuid, sqlx::Error> {
        let row: (Uuid,) = sqlx::query_as(
            "INSERT INTO users (store_id, name, email, password_hash, role) VALUES ($1, $2, $3, $4, $5) RETURNING id"
        )
        .bind(store_id)
        .bind(name)
        .bind(email)
        .bind(password_hash)
        .bind(role)
        .fetch_one(&mut **tx)
        .await?;
        Ok(row.0)
    }

    pub async fn get_user_by_email(pool: &PgPool, email: &str) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, store_id, name, email, password_hash, role, is_active, created_at, updated_at, deleted_at \
             FROM users WHERE email = $1 AND deleted_at IS NULL"
        )
        .bind(email)
        .fetch_optional(pool)
        .await
    }

    pub async fn get_user_by_id(pool: &PgPool, id: Uuid) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, store_id, name, email, password_hash, role, is_active, created_at, updated_at, deleted_at \
             FROM users WHERE id = $1 AND deleted_at IS NULL"
        )
        .bind(id)
        .fetch_optional(pool)
        .await
    }

    pub async fn save_refresh_token(
        pool: &PgPool,
        user_id: Uuid,
        token: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES ($1, $2, $3)"
        )
        .bind(user_id)
        .bind(token)
        .bind(expires_at)
        .execute(pool)
        .await?;
        Ok(())
    }

    pub async fn get_refresh_token(pool: &PgPool, token: &str) -> Result<Option<RefreshToken>, sqlx::Error> {
        sqlx::query_as::<_, RefreshToken>(
            "SELECT id, user_id, token, expires_at, created_at, revoked_at \
             FROM refresh_tokens WHERE token = $1 AND revoked_at IS NULL"
        )
        .bind(token)
        .fetch_optional(pool)
        .await
    }

    pub async fn revoke_refresh_token(pool: &PgPool, token: &str) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = CURRENT_TIMESTAMP WHERE token = $1"
        )
        .bind(token)
        .execute(pool)
        .await?;
        Ok(())
    }
}
