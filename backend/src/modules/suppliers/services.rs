use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use crate::common::pagination::{PageQuery, PageResult};
use crate::modules::suppliers::dtos::{SupplierRequest, SupplierResponse};
use crate::modules::suppliers::repositories::SupplierRepository;
use crate::modules::suppliers::models::Supplier;

pub struct SupplierService;

impl SupplierService {
    pub async fn create(
        pool: &PgPool,
        store_id: Uuid,
        req: SupplierRequest,
    ) -> Result<SupplierResponse, AppError> {
        // Enforce store-level supplier name uniqueness
        if let Some(_) = SupplierRepository::get_by_name(pool, store_id, &req.name).await? {
            return Err(AppError::Conflict(format!("Supplier with name '{}' already exists", req.name)));
        }

        let supplier = SupplierRepository::create(
            pool,
            store_id,
            &req.name,
            req.contact_name.as_deref(),
            req.phone.as_deref(),
            req.email.as_deref(),
            req.address.as_deref(),
        )
        .await?;

        Ok(to_response(supplier))
    }

    pub async fn get(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<SupplierResponse, AppError> {
        let supplier = SupplierRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Supplier not found".to_string()))?;
        Ok(to_response(supplier))
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        query: PageQuery,
    ) -> Result<PageResult<SupplierResponse>, AppError> {
        let offset = query.offset();
        let limit = query.limit();
        let (items, total) = SupplierRepository::list(pool, store_id, offset, limit, query.search.as_deref()).await?;
        
        let responses = items.into_iter().map(to_response).collect();
        Ok(PageResult::new(responses, total, query.page(), limit))
    }

    pub async fn update(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
        req: SupplierRequest,
    ) -> Result<SupplierResponse, AppError> {
        let existing = SupplierRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Supplier not found".to_string()))?;

        // If editing name, make sure new name is not a duplicate
        if existing.name != req.name {
            if let Some(_) = SupplierRepository::get_by_name(pool, store_id, &req.name).await? {
                return Err(AppError::Conflict(format!("Supplier with name '{}' already exists", req.name)));
            }
        }

        let supplier = SupplierRepository::update(
            pool,
            store_id,
            id,
            &req.name,
            req.contact_name.as_deref(),
            req.phone.as_deref(),
            req.email.as_deref(),
            req.address.as_deref(),
        )
        .await?;

        Ok(to_response(supplier))
    }

    pub async fn delete(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<(), AppError> {
        SupplierRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Supplier not found".to_string()))?;

        SupplierRepository::delete(pool, store_id, id).await?;
        Ok(())
    }
}

fn to_response(supplier: Supplier) -> SupplierResponse {
    SupplierResponse {
        id: supplier.id,
        store_id: supplier.store_id,
        name: supplier.name,
        contact_name: supplier.contact_name,
        phone: supplier.phone,
        email: supplier.email,
        address: supplier.address,
        created_at: supplier.created_at,
        updated_at: supplier.updated_at,
    }
}
