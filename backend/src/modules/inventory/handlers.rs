use axum::{
    extract::{Query, State},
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
use crate::modules::inventory::dtos::{StockAdjustmentRequest, StockMovementResponse};
use crate::modules::inventory::services::InventoryService;

#[derive(Debug, Deserialize)]
pub struct StockMovementListQuery {
    pub product_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_optional_i64")]
    pub page: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_optional_i64")]
    pub limit: Option<i64>,
    pub search: Option<String>,
}

pub async fn list_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Query(query): Query<StockMovementListQuery>,
) -> Result<Json<ApiResponse<PageResult<StockMovementResponse>>>, AppError> {
    let pagination = PageQuery {
        page: query.page,
        limit: query.limit,
        search: query.search,
    };
    let res = InventoryService::list(&pool, claims.store_id, pagination, query.product_id).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn adjust_stock_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Json(payload): Json<StockAdjustmentRequest>,
) -> Result<Json<ApiResponse<StockMovementResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = InventoryService::adjust_stock(&pool, claims.store_id, req).await?;
    Ok(Json(ApiResponse::new(res)))
}
