use axum::{
    extract::{Path, Query, State},
    Json,
};
use sqlx::PgPool;
use uuid::Uuid;
use serde::Deserialize;
use chrono::NaiveDate;

use crate::errors::AppError;
use crate::middleware::auth::Claims;
use crate::common::responses::ApiResponse;
use crate::common::pagination::{deserialize_optional_i64, PageQuery, PageResult};
use crate::common::validation::ValidateRequest;
use crate::modules::expenses::dtos::{ExpenseRequest, ExpenseResponse};
use crate::modules::expenses::services::ExpenseService;

#[derive(Debug, Deserialize)]
pub struct ExpenseListQuery {
    pub category: Option<String>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    #[serde(default, deserialize_with = "deserialize_optional_i64")]
    pub page: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_optional_i64")]
    pub limit: Option<i64>,
    pub search: Option<String>,
}

pub async fn list_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Query(query): Query<ExpenseListQuery>,
) -> Result<Json<ApiResponse<PageResult<ExpenseResponse>>>, AppError> {
    let pagination = PageQuery {
        page: query.page,
        limit: query.limit,
        search: query.search,
    };
    let res = ExpenseService::list(
        &pool,
        claims.store_id,
        pagination,
        query.category,
        query.start_date,
        query.end_date,
    )
    .await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn create_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Json(payload): Json<ExpenseRequest>,
) -> Result<Json<ApiResponse<ExpenseResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = ExpenseService::create(&pool, claims.store_id, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn get_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ExpenseResponse>>, AppError> {
    let res = ExpenseService::get(&pool, claims.store_id, id).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn update_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
    Json(payload): Json<ExpenseRequest>,
) -> Result<Json<ApiResponse<ExpenseResponse>>, AppError> {
    let req = payload.validate_request()?;
    let res = ExpenseService::update(&pool, claims.store_id, id, req).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn delete_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    ExpenseService::delete(&pool, claims.store_id, id).await?;
    Ok(Json(ApiResponse::new(())))
}
