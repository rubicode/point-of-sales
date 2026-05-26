use axum::{
    extract::{State, Query},
    Json,
};
use sqlx::PgPool;

use crate::errors::AppError;
use crate::middleware::auth::Claims;
use crate::common::responses::ApiResponse;
use crate::modules::reports::dtos::{DashboardReportResponse, TransactionReportQuery, TransactionReportResponse};
use crate::modules::reports::services::ReportsService;

pub async fn get_dashboard_handler(
    State(pool): State<PgPool>,
    claims: Claims,
) -> Result<Json<ApiResponse<DashboardReportResponse>>, AppError> {
    let res = ReportsService::get_dashboard_report(&pool, claims.store_id).await?;
    Ok(Json(ApiResponse::new(res)))
}

pub async fn get_transaction_report_handler(
    State(pool): State<PgPool>,
    claims: Claims,
    Query(query): Query<TransactionReportQuery>,
) -> Result<Json<ApiResponse<TransactionReportResponse>>, AppError> {
    let res = ReportsService::get_transaction_report(
        &pool,
        claims.store_id,
        query.start_date,
        query.end_date,
    )
    .await?;
    Ok(Json(ApiResponse::new(res)))
}
