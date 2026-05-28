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
use crate::modules::purchases::dtos::{
    PurchaseOrderRequest, PurchaseOrderResponse, UpdatePurchaseStatusRequest
};
use crate::modules::purchases::services::PurchasesService;

#[derive(Debug, Deserialize)]
pub struct PurchaseListQuery {
    pub status: Option<String>,
    pub supplier_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_optional_i64")]
    pub page: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_optional_i64")]
    pub limit: Option<i64>,
    pub search: Option<String>,
}

pub async fn list_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Query(query): Query<PurchaseListQuery>,
) -> Result<Json<ApiResponse<PageResult<PurchaseOrderResponse>>>, AppError> {
    let pagination = PageQuery {
        page: query.page,
        limit: query.limit,
        search: query.search,
    };
    let res = PurchasesService::list(
        &pool,
        claims.store_id,
        pagination,
        query.status,
        query.supplier_id,
    )
    .await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn create_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Json(payload): Json<PurchaseOrderRequest>,
) -> Result<Json<ApiResponse<PurchaseOrderResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = PurchasesService::create(&pool, claims.store_id, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn get_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<PurchaseOrderResponse>>, AppError> {
    let res = PurchasesService::get(&pool, claims.store_id, id).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn update_status_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatePurchaseStatusRequest>,
) -> Result<Json<ApiResponse<PurchaseOrderResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = PurchasesService::update_status(&pool, claims.store_id, id, req).await?;
    Ok(Json(ApiResponse::new(res)))
}
