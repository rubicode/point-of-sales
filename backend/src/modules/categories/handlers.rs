use axum::{
    extract::{Path, Query, State},
    Json,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use crate::middleware::auth::Claims;
use crate::common::responses::ApiResponse;
use crate::common::pagination::{PageQuery, PageResult};
use crate::common::validation::ValidateRequest;
use crate::modules::categories::dtos::{CategoryRequest, CategoryResponse};
use crate::modules::categories::services::CategoryService;

pub async fn list_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Query(query): Query<PageQuery>,
) -> Result<Json<ApiResponse<PageResult<CategoryResponse>>>, AppError> {
    let res = CategoryService::list(&pool, claims.store_id, query).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn create_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Json(payload): Json<CategoryRequest>,
) -> Result<Json<ApiResponse<CategoryResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = CategoryService::create(&pool, claims.store_id, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn get_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<CategoryResponse>>, AppError> {
    let res = CategoryService::get(&pool, claims.store_id, id).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn update_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
    Json(payload): Json<CategoryRequest>,
) -> Result<Json<ApiResponse<CategoryResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = CategoryService::update(&pool, claims.store_id, id, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn delete_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    CategoryService::delete(&pool, claims.store_id, id).await?;
    Ok(Json(ApiResponse::new(())))
}
