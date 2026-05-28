use std::env;
use dotenvy::dotenv;
use tracing::info;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub port: u16,
    pub host: String,
}

impl Config {
    pub fn load() -> Self {
        // Ignore error if .env doesn't exist
        let _ = dotenv();

        let database_url = env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set in environment or .env file");
        
        let redis_url = env::var("REDIS_URL")
            .unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());

        let jwt_secret = env::var("JWT_SECRET")
            .unwrap_or_else(|_| "super-secret-dev-jwt-key-pos-system-must-be-changed-in-prod-123456789".to_string());

        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(8080);

        let host = env::var("HOST")
            .unwrap_or_else(|_| "127.0.0.1".to_string());

        info!("Configuration loaded successfully");

        Self {
            database_url,
            redis_url,
            jwt_secret,
            port,
            host,
        }
    }
}
