use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use crate::common::pagination::{PageQuery, PageResult};
use crate::modules::products::dtos::{ProductRequest, ProductResponse};
use crate::modules::products::repositories::ProductRepository;
use crate::modules::products::models::ProductWithRelations;
use crate::modules::categories::repositories::CategoryRepository;
use crate::modules::suppliers::repositories::SupplierRepository;

pub struct ProductService;

impl ProductService {
    pub async fn create(
        pool: &PgPool,
        store_id: Uuid,
        req: ProductRequest,
    ) -> Result<ProductResponse, AppError> {
        // 1. Verify Category exists if provided
        if let Some(cat_id) = req.category_id {
            if CategoryRepository::get_by_id(pool, store_id, cat_id).await?.is_none() {
                return Err(AppError::NotFound(format!("Category with ID '{}' not found", cat_id)));
            }
        }

        // 2. Verify Supplier exists if provided
        if let Some(sup_id) = req.supplier_id {
            if SupplierRepository::get_by_id(pool, store_id, sup_id).await?.is_none() {
                return Err(AppError::NotFound(format!("Supplier with ID '{}' not found", sup_id)));
            }
        }

        // 3. Verify SKU uniqueness
        if let Some(_) = ProductRepository::get_by_sku(pool, store_id, &req.sku).await? {
            return Err(AppError::Conflict(format!("Product with SKU '{}' already exists", req.sku)));
        }

        // 4. Verify Barcode uniqueness if provided
        if let Some(ref barcode) = req.barcode {
            if !barcode.trim().is_empty() {
                if let Some(_) = ProductRepository::get_by_barcode(pool, store_id, barcode).await? {
                    return Err(AppError::Conflict(format!("Product with Barcode '{}' already exists", barcode)));
                }
            }
        }

        let product = ProductRepository::create(
            pool,
            store_id,
            req.category_id,
            req.supplier_id,
            &req.sku,
            req.barcode.as_deref(),
            &req.name,
            req.description.as_deref(),
            req.purchase_price,
            req.selling_price,
            req.min_stock,
            req.is_active,
        )
        .await?;

        // To return full info including Category/Supplier names, let's fetch by ID
        let detailed = ProductRepository::get_by_id(pool, store_id, product.id)
            .await?
            .ok_or_else(|| AppError::NotFound("Product not found after creation".to_string()))?;

        Ok(to_response(detailed))
    }

    pub async fn get(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<ProductResponse, AppError> {
        let detailed = ProductRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Product not found".to_string()))?;
        Ok(to_response(detailed))
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        query: PageQuery,
        category_id: Option<Uuid>,
        supplier_id: Option<Uuid>,
    ) -> Result<PageResult<ProductResponse>, AppError> {
        let offset = query.offset();
        let limit = query.limit();
        let (items, total) = ProductRepository::list(
            pool,
            store_id,
            offset,
            limit,
            category_id,
            supplier_id,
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
        req: ProductRequest,
    ) -> Result<ProductResponse, AppError> {
        let existing = ProductRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Product not found".to_string()))?;

        // 1. Verify Category exists if provided
        if let Some(cat_id) = req.category_id {
            if CategoryRepository::get_by_id(pool, store_id, cat_id).await?.is_none() {
                return Err(AppError::NotFound(format!("Category with ID '{}' not found", cat_id)));
            }
        }

        // 2. Verify Supplier exists if provided
        if let Some(sup_id) = req.supplier_id {
            if SupplierRepository::get_by_id(pool, store_id, sup_id).await?.is_none() {
                return Err(AppError::NotFound(format!("Supplier with ID '{}' not found", sup_id)));
            }
        }

        // 3. Verify SKU uniqueness if changing
        if existing.sku != req.sku {
            if let Some(_) = ProductRepository::get_by_sku(pool, store_id, &req.sku).await? {
                return Err(AppError::Conflict(format!("Product with SKU '{}' already exists", req.sku)));
            }
        }

        // 4. Verify Barcode uniqueness if changing and provided
        if existing.barcode != req.barcode {
            if let Some(ref barcode) = req.barcode {
                if !barcode.trim().is_empty() {
                    if let Some(_) = ProductRepository::get_by_barcode(pool, store_id, barcode).await? {
                        return Err(AppError::Conflict(format!("Product with Barcode '{}' already exists", barcode)));
                    }
                }
            }
        }

        let _product = ProductRepository::update(
            pool,
            store_id,
            id,
            req.category_id,
            req.supplier_id,
            &req.sku,
            req.barcode.as_deref(),
            &req.name,
            req.description.as_deref(),
            req.purchase_price,
            req.selling_price,
            req.min_stock,
            req.is_active,
        )
        .await?;

        // Fetch detailed product with name relations
        let detailed = ProductRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Product not found after update".to_string()))?;

        Ok(to_response(detailed))
    }

    pub async fn delete(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<(), AppError> {
        ProductRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Product not found".to_string()))?;

        ProductRepository::delete(pool, store_id, id).await?;
        Ok(())
    }
}

fn to_response(product: ProductWithRelations) -> ProductResponse {
    ProductResponse {
        id: product.id,
        store_id: product.store_id,
        category_id: product.category_id,
        category_name: product.category_name,
        supplier_id: product.supplier_id,
        supplier_name: product.supplier_name,
        sku: product.sku,
        barcode: product.barcode,
        name: product.name,
        description: product.description,
        purchase_price: product.purchase_price,
        selling_price: product.selling_price,
        stock: product.stock,
        min_stock: product.min_stock,
        is_active: product.is_active,
        created_at: product.created_at,
        updated_at: product.updated_at,
    }
}
