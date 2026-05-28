use axum::{Extension, Router};
use tower_http::cors::{Any, CorsLayer};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use sqlx::postgres::PgPoolOptions;

mod config;
mod errors;
mod common;
mod middleware;
mod modules;

use crate::config::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "backend=info,axum=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting SaaS POS Backend Monolith...");

    // 2. Load configurations
    let config = Config::load();

    // 3. Setup database connection pool
    info!("Connecting to PostgreSQL database...");
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(&config.database_url)
        .await?;
    info!("Database connected successfully.");

    // 4. Run automatic migrations
    info!("Running database migrations...");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;
    info!("Database migrations executed successfully.");

    // 5. Setup CORS policies
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Connect to Redis
    info!("Connecting to Redis session store at {}...", config.redis_url);
    let redis_manager = crate::common::redis::RedisSessionManager::new(&config.redis_url)
        .map_err(|e| anyhow::anyhow!("Failed to connect to Redis: {}", e))?;

    // 6. Build application router
    let app = Router::new()
        .merge(modules::router())
        .layer(cors)
        .layer(Extension(config.clone()))
        .layer(Extension(redis_manager))
        .with_state(pool);

    // 7. Bind TCP listener and serve
    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    info!("HTTP server running on http://{}", addr);
    
    axum::serve(listener, app).await?;

    Ok(())
}
