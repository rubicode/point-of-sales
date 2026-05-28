use axum::{
    async_trait,
    extract::FromRequestParts,
    http::request::Parts,
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::errors::AppError;
use crate::config::Config;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: Uuid,       // User ID
    pub store_id: Uuid,  // Tenant Store ID
    pub role: String,    // admin, cashier, manager
    pub exp: i64,
}

#[async_trait]
impl<S> FromRequestParts<S> for Claims
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extract token from Authorization header
        let auth_header = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Missing authorization token".to_string()))?;

        if !auth_header.starts_with("Bearer ") {
            return Err(AppError::Unauthorized("Invalid authorization scheme".to_string()));
        }

        let token = &auth_header[7..];

        // Retrieve JWT Secret from Axum state or app extension
        let config = parts
            .extensions
            .get::<Config>()
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Application config not found in request extensions")))?;

        let redis_manager = parts
            .extensions
            .get::<crate::common::redis::RedisSessionManager>()
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Redis Session Manager not found in request extensions")))?;

        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|e| {
            let msg = match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => "Token has expired".to_string(),
                _ => format!("Invalid token: {}", e),
            };
            AppError::Unauthorized(msg)
        })?;

        // Verify session in Redis
        let session_active = redis_manager.get_session(token_data.claims.sub).await?;
        if session_active.is_none() {
            return Err(AppError::Unauthorized("Session expired or logged out".to_string()));
        }

        Ok(token_data.claims)
    }
}
