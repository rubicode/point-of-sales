use axum::{
    extract::{Path, Query, State},
    Json,
};
use sqlx::PgPool;
use uuid::Uuid;
use serde::Deserialize;

use crate::errors::AppError;
use crate::middleware::auth::Claims;
use crate::common::responses::ApiResponse;
use crate::common::pagination::{PageQuery, PageResult};
use crate::common::validation::ValidateRequest;
use crate::modules::products::dtos::{ProductRequest, ProductResponse};
use crate::modules::products::services::ProductService;

#[derive(Debug, Deserialize)]
pub struct ProductListQuery {
    pub category_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    #[serde(flatten)]
    pub pagination: PageQuery,
}

pub async fn list_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Query(query): Query<ProductListQuery>,
) -> Result<Json<ApiResponse<PageResult<ProductResponse>>>, AppError> {
    let res = ProductService::list(&pool, claims.store_id, query.pagination, query.category_id, query.supplier_id).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn create_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Json(payload): Json<ProductRequest>,
) -> Result<Json<ApiResponse<ProductResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = ProductService::create(&pool, claims.store_id, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn get_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ProductResponse>>, AppError> {
    let res = ProductService::get(&pool, claims.store_id, id).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn update_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
    Json(payload): Json<ProductRequest>,
) -> Result<Json<ApiResponse<ProductResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = ProductService::update(&pool, claims.store_id, id, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn delete_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    ProductService::delete(&pool, claims.store_id, id).await?;
    Ok(Json(ApiResponse::new(())))
}
