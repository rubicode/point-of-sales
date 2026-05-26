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
use crate::common::pagination::{deserialize_optional_i64, PageQuery, PageResult};
use crate::common::validation::ValidateRequest;
use crate::modules::sales::dtos::{SaleRequest, SaleResponse};
use crate::modules::sales::services::SalesService;

#[derive(Debug, Deserialize)]
pub struct SaleListQuery {
    #[serde(default, deserialize_with = "deserialize_optional_i64")]
    pub page: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_optional_i64")]
    pub limit: Option<i64>,
    pub search: Option<String>,
}

pub async fn list_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Query(query): Query<SaleListQuery>,
) -> Result<Json<ApiResponse<PageResult<SaleResponse>>>, AppError> {
    let pagination = PageQuery {
        page: query.page,
        limit: query.limit,
        search: query.search,
    };
    let res = SalesService::list(&pool, claims.store_id, pagination).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn checkout_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Json(payload): Json<SaleRequest>,
) -> Result<Json<ApiResponse<SaleResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = SalesService::checkout(&pool, claims.store_id, claims.sub, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn get_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<SaleResponse>>, AppError> {
    let res = SalesService::get(&pool, claims.store_id, id).await?;
    Ok(Json(ApiResponse::new(res)))
}
