use axum::{
    extract::State,
    Extension,
    Json,
};
use sqlx::PgPool;

use crate::errors::AppError;
use crate::config::Config;
use crate::middleware::auth::Claims;
use crate::common::responses::ApiResponse;
use crate::common::validation::ValidateRequest;
use crate::modules::auth::dtos::{RegisterRequest, LoginRequest, RefreshRequest, AuthResponse, UserResponse};
use crate::modules::auth::services::AuthService;

pub async fn register_handler(
    State(pool): State<PgPool>,
    Extension(config): Extension<Config>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = AuthService::register(&pool, &config, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn login_handler(
    State(pool): State<PgPool>,
    Extension(config): Extension<Config>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = AuthService::login(&pool, &config, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn refresh_handler(
    State(pool): State<PgPool>,
    Extension(config): Extension<Config>,
    Json(payload): Json<RefreshRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = AuthService::refresh(&pool, &config, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn profile_handler(
    State(pool): State<PgPool>,
    claims: Claims,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let res = AuthService::get_profile(&pool, claims.sub).await?;
    Ok(Json(ApiResponse::new(res)))
}
