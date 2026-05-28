use sqlx::PgPool;
use uuid::Uuid;
use chrono::{Utc, Duration};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use jsonwebtoken::{encode, Header, EncodingKey};

use crate::errors::AppError;
use crate::config::Config;
use crate::middleware::auth::Claims;
use crate::modules::auth::dtos::{RegisterRequest, LoginRequest, RefreshRequest, AuthResponse, UserResponse};
use crate::modules::auth::repositories::AuthRepository;

pub struct AuthService;

impl AuthService {
    pub async fn register(
        pool: &PgPool,
        config: &Config,
        redis: &crate::common::redis::RedisSessionManager,
        req: RegisterRequest,
    ) -> Result<AuthResponse, AppError> {
        // Check if user already exists
        if let Some(_) = AuthRepository::get_user_by_email(pool, &req.email).await? {
            return Err(AppError::Conflict("Email is already registered".to_string()));
        }

        // Hash the password using Argon2
        let password_hash = hash_password(&req.password)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to hash password: {}", e)))?;

        // Start transaction
        let mut tx = pool.begin().await?;

        // Create store first
        let store_id = match AuthRepository::create_store(&mut tx, &req.store_name).await {
            Ok(id) => id,
            Err(e) => {
                let _ = tx.rollback().await;
                return Err(AppError::Database(e));
            }
        };

        // Create the admin user
        let user_id = match AuthRepository::create_user(&mut tx, store_id, &req.name, &req.email, &password_hash, "admin").await {
            Ok(id) => id,
            Err(e) => {
                let _ = tx.rollback().await;
                return Err(AppError::Database(e));
            }
        };

        // Commit transaction
        tx.commit().await?;

        // Generate tokens
        let access_token = generate_access_token(user_id, store_id, "admin", &config.jwt_secret)?;
        let refresh_token = generate_secure_token();

        // Save refresh token to database
        let expires_at = Utc::now() + Duration::days(7);
        AuthRepository::save_refresh_token(pool, user_id, &refresh_token, expires_at).await?;

        // Save session in Redis
        let claims = Claims {
            sub: user_id,
            store_id,
            role: "admin".to_string(),
            exp: (Utc::now() + Duration::hours(24)).timestamp(),
        };
        redis.set_session(user_id, &claims, 86400).await?;

        Ok(AuthResponse {
            access_token,
            refresh_token,
            user: UserResponse {
                id: user_id,
                store_id,
                name: req.name,
                email: req.email,
                role: "admin".to_string(),
            },
        })
    }

    pub async fn login(
        pool: &PgPool,
        config: &Config,
        redis: &crate::common::redis::RedisSessionManager,
        req: LoginRequest,
    ) -> Result<AuthResponse, AppError> {
        let user = AuthRepository::get_user_by_email(pool, &req.email).await?
            .ok_or_else(|| AppError::Unauthorized("Invalid email or password".to_string()))?;

        if !user.is_active {
            return Err(AppError::Forbidden("Your account has been deactivated".to_string()));
        }

        // Verify password
        let is_valid = verify_password(&req.password, &user.password_hash)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Password validation error: {}", e)))?;

        if !is_valid {
            return Err(AppError::Unauthorized("Invalid email or password".to_string()));
        }

        // Generate tokens
        let access_token = generate_access_token(user.id, user.store_id, &user.role, &config.jwt_secret)?;
        let refresh_token = generate_secure_token();

        // Save refresh token to database
        let expires_at = Utc::now() + Duration::days(7);
        AuthRepository::save_refresh_token(pool, user.id, &refresh_token, expires_at).await?;

        // Save session in Redis
        let claims = Claims {
            sub: user.id,
            store_id: user.store_id,
            role: user.role.clone(),
            exp: (Utc::now() + Duration::hours(24)).timestamp(),
        };
        redis.set_session(user.id, &claims, 86400).await?;

        Ok(AuthResponse {
            access_token,
            refresh_token,
            user: UserResponse {
                id: user.id,
                store_id: user.store_id,
                name: user.name,
                email: user.email,
                role: user.role,
            },
        })
    }

    pub async fn refresh(
        pool: &PgPool,
        config: &Config,
        redis: &crate::common::redis::RedisSessionManager,
        req: RefreshRequest,
    ) -> Result<AuthResponse, AppError> {
        let rt = AuthRepository::get_refresh_token(pool, &req.refresh_token).await?
            .ok_or_else(|| AppError::Unauthorized("Invalid or expired refresh token".to_string()))?;

        if rt.expires_at < Utc::now() {
            return Err(AppError::Unauthorized("Refresh token has expired".to_string()));
        }

        let user = AuthRepository::get_user_by_id(pool, rt.user_id).await?
            .ok_or_else(|| AppError::Unauthorized("User associated with token not found".to_string()))?;

        if !user.is_active {
            return Err(AppError::Forbidden("Your account has been deactivated".to_string()));
        }

        // Revoke current token
        AuthRepository::revoke_refresh_token(pool, &req.refresh_token).await?;

        // Generate new tokens
        let access_token = generate_access_token(user.id, user.store_id, &user.role, &config.jwt_secret)?;
        let refresh_token = generate_secure_token();

        // Save new refresh token
        let expires_at = Utc::now() + Duration::days(7);
        AuthRepository::save_refresh_token(pool, user.id, &refresh_token, expires_at).await?;

        // Save session in Redis
        let claims = Claims {
            sub: user.id,
            store_id: user.store_id,
            role: user.role.clone(),
            exp: (Utc::now() + Duration::hours(24)).timestamp(),
        };
        redis.set_session(user.id, &claims, 86400).await?;

        Ok(AuthResponse {
            access_token,
            refresh_token,
            user: UserResponse {
                id: user.id,
                store_id: user.store_id,
                name: user.name,
                email: user.email,
                role: user.role,
            },
        })
    }

    pub async fn get_profile(
        pool: &PgPool,
        user_id: Uuid,
    ) -> Result<UserResponse, AppError> {
        let user = AuthRepository::get_user_by_id(pool, user_id).await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        Ok(UserResponse {
            id: user.id,
            store_id: user.store_id,
            name: user.name,
            email: user.email,
            role: user.role,
        })
    }
}

// Security Helpers
fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2.hash_password(password.as_bytes(), &salt)?.to_string();
    Ok(hash)
}

fn verify_password(password: &str, hash: &str) -> Result<bool, argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(hash)?;
    let argon2 = Argon2::default();
    let result = argon2.verify_password(password.as_bytes(), &parsed_hash);
    match result {
        Ok(_) => Ok(true),
        Err(argon2::password_hash::Error::Password) => Ok(false),
        Err(e) => Err(e),
    }
}

fn generate_access_token(
    user_id: Uuid,
    store_id: Uuid,
    role: &str,
    jwt_secret: &str,
) -> Result<String, AppError> {
    let exp = (Utc::now() + Duration::hours(24)).timestamp();
    let claims = Claims {
        sub: user_id,
        store_id,
        role: role.to_string(),
        exp,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to encode token: {}", e)))
}

fn generate_secure_token() -> String {
    format!("rt_{}", Uuid::new_v4().to_string().replace("-", ""))
}
