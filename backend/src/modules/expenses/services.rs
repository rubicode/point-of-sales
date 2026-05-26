use sqlx::PgPool;
use uuid::Uuid;
use crate::errors::AppError;
use crate::common::pagination::{PageQuery, PageResult};
use crate::modules::expenses::dtos::{ExpenseRequest, ExpenseResponse};
use crate::modules::expenses::repositories::ExpenseRepository;
use crate::modules::expenses::models::Expense;
use chrono::NaiveDate;

pub struct ExpenseService;

impl ExpenseService {
    pub async fn create(
        pool: &PgPool,
        store_id: Uuid,
        req: ExpenseRequest,
    ) -> Result<ExpenseResponse, AppError> {
        let expense = ExpenseRepository::create(
            pool,
            store_id,
            &req.category,
            req.amount,
            req.description.as_deref(),
            req.expense_date,
        )
        .await?;
        Ok(to_response(expense))
    }

    pub async fn get(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<ExpenseResponse, AppError> {
        let expense = ExpenseRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Expense record not found".to_string()))?;
        Ok(to_response(expense))
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        query: PageQuery,
        category: Option<String>,
        start_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
    ) -> Result<PageResult<ExpenseResponse>, AppError> {
        let offset = query.offset();
        let limit = query.limit();
        let (items, total) = ExpenseRepository::list(
            pool,
            store_id,
            offset,
            limit,
            category.as_deref(),
            start_date,
            end_date,
            query.search.as_deref(),
        )
        .await?;

        let responses = items.into_iter().map(to_response).collect();
        Ok(PageResult::new(responses, total, query.page(), limit))
    }

    pub async fn update(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
        req: ExpenseRequest,
    ) -> Result<ExpenseResponse, AppError> {
        ExpenseRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Expense record not found".to_string()))?;

        let expense = ExpenseRepository::update(
            pool,
            store_id,
            id,
            &req.category,
            req.amount,
            req.description.as_deref(),
            req.expense_date,
        )
        .await?;
        Ok(to_response(expense))
    }

    pub async fn delete(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<(), AppError> {
        ExpenseRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Expense record not found".to_string()))?;

        ExpenseRepository::delete(pool, store_id, id).await?;
        Ok(())
    }
}

fn to_response(expense: Expense) -> ExpenseResponse {
    ExpenseResponse {
        id: expense.id,
        store_id: expense.store_id,
        category: expense.category,
        amount: expense.amount,
        description: expense.description,
        expense_date: expense.expense_date,
        created_at: expense.created_at,
        updated_at: expense.updated_at,
    }
}
