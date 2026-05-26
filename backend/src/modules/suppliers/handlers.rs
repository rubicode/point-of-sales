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
use crate::modules::suppliers::dtos::{SupplierRequest, SupplierResponse};
use crate::modules::suppliers::services::SupplierService;

pub async fn list_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Query(query): Query<PageQuery>,
) -> Result<Json<ApiResponse<PageResult<SupplierResponse>>>, AppError> {
    let res = SupplierService::list(&pool, claims.store_id, query).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn create_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Json(payload): Json<SupplierRequest>,
) -> Result<Json<ApiResponse<SupplierResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = SupplierService::create(&pool, claims.store_id, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn get_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<SupplierResponse>>, AppError> {
    let res = SupplierService::get(&pool, claims.store_id, id).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn update_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
    Json(payload): Json<SupplierRequest>,
) -> Result<Json<ApiResponse<SupplierResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = SupplierService::update(&pool, claims.store_id, id, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn delete_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    SupplierService::delete(&pool, claims.store_id, id).await?;
    Ok(Json(ApiResponse::new(())))
}
