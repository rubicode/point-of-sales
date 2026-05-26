use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use crate::common::pagination::{PageQuery, PageResult};
use crate::modules::categories::dtos::{CategoryRequest, CategoryResponse};
use crate::modules::categories::repositories::CategoryRepository;
use crate::modules::categories::models::Category;

pub struct CategoryService;

impl CategoryService {
    pub async fn create(
        pool: &PgPool,
        store_id: Uuid,
        req: CategoryRequest,
    ) -> Result<CategoryResponse, AppError> {
        // Enforce store-level category name uniqueness
        if let Some(_) = CategoryRepository::get_by_name(pool, store_id, &req.name).await? {
            return Err(AppError::Conflict(format!("Category with name '{}' already exists", req.name)));
        }

        let cat = CategoryRepository::create(pool, store_id, &req.name, req.description.as_deref()).await?;
        Ok(to_response(cat))
    }

    pub async fn get(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<CategoryResponse, AppError> {
        let cat = CategoryRepository::get_by_id(pool, store_id, id).await?
            .ok_or_else(|| AppError::NotFound("Category not found".to_string()))?;
        Ok(to_response(cat))
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        query: PageQuery,
    ) -> Result<PageResult<CategoryResponse>, AppError> {
        let offset = query.offset();
        let limit = query.limit();
        let (items, total) = CategoryRepository::list(pool, store_id, offset, limit, query.search.as_deref()).await?;
        
        let responses = items.into_iter().map(to_response).collect();
        Ok(PageResult::new(responses, total, query.page(), limit))
    }

    pub async fn update(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
        req: CategoryRequest,
    ) -> Result<CategoryResponse, AppError> {
        let existing = CategoryRepository::get_by_id(pool, store_id, id).await?
            .ok_or_else(|| AppError::NotFound("Category not found".to_string()))?;

        // If editing name, make sure new name is not a duplicate
        if existing.name != req.name {
            if let Some(_) = CategoryRepository::get_by_name(pool, store_id, &req.name).await? {
                return Err(AppError::Conflict(format!("Category with name '{}' already exists", req.name)));
            }
        }

        let cat = CategoryRepository::update(pool, store_id, id, &req.name, req.description.as_deref()).await?;
        Ok(to_response(cat))
    }

    pub async fn delete(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<(), AppError> {
        CategoryRepository::get_by_id(pool, store_id, id).await?
            .ok_or_else(|| AppError::NotFound("Category not found".to_string()))?;

        CategoryRepository::delete(pool, store_id, id).await?;
        Ok(())
    }
}

fn to_response(cat: Category) -> CategoryResponse {
    CategoryResponse {
        id: cat.id,
        store_id: cat.store_id,
        name: cat.name,
        description: cat.description,
        created_at: cat.created_at,
        updated_at: cat.updated_at,
    }
}
