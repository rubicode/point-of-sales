use redis::{Client, AsyncCommands};
use uuid::Uuid;
use crate::middleware::auth::Claims;
use crate::errors::AppError;

#[derive(Clone, Debug)]
pub struct RedisSessionManager {
    client: Client,
}

impl RedisSessionManager {
    pub fn new(redis_url: &str) -> Result<Self, redis::RedisError> {
        let client = Client::open(redis_url)?;
        Ok(Self { client })
    }

    pub async fn set_session(&self, user_id: Uuid, claims: &Claims, ttl_seconds: u64) -> Result<(), AppError> {
        let mut conn = self.client.get_multiplexed_tokio_connection().await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to connect to Redis: {}", e)))?;
        
        let session_key = format!("session:{}", user_id);
        let claims_json = serde_json::to_string(claims)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to serialize claims: {}", e)))?;

        // Write session to Redis with TTL
        let _: () = conn.set_ex(session_key, claims_json, ttl_seconds).await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to write session to Redis: {}", e)))?;
        
        Ok(())
    }

    pub async fn get_session(&self, user_id: Uuid) -> Result<Option<Claims>, AppError> {
        let mut conn = self.client.get_multiplexed_tokio_connection().await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to connect to Redis: {}", e)))?;
        
        let session_key = format!("session:{}", user_id);
        let res: Option<String> = conn.get(session_key).await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to read session from Redis: {}", e)))?;
        
        match res {
            Some(claims_str) => {
                let claims = serde_json::from_str(&claims_str)
                    .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to deserialize claims: {}", e)))?;
                Ok(Some(claims))
            }
            None => Ok(None)
        }
    }

    pub async fn delete_session(&self, user_id: Uuid) -> Result<(), AppError> {
        let mut conn = self.client.get_multiplexed_tokio_connection().await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to connect to Redis: {}", e)))?;
        
        let session_key = format!("session:{}", user_id);
        let _: () = conn.del(session_key).await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to delete session from Redis: {}", e)))?;
        
        Ok(())
    }
}
