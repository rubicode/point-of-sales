use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;
use chrono::Utc;

use crate::errors::AppError;
use crate::common::pagination::{PageQuery, PageResult};
use crate::modules::purchases::dtos::{
    PurchaseOrderItemResponse, PurchaseOrderRequest, PurchaseOrderResponse, UpdatePurchaseStatusRequest
};
use crate::modules::purchases::repositories::PurchasesRepository;
use crate::modules::inventory::repositories::InventoryRepository;

pub struct PurchasesService;

impl PurchasesService {
    pub async fn create(
        pool: &PgPool,
        store_id: Uuid,
        req: PurchaseOrderRequest,
    ) -> Result<PurchaseOrderResponse, AppError> {
        let mut tx = pool.begin().await?;

        // 1. Verify supplier exists
        let supplier_exists: Option<(String,)> = sqlx::query_as(
            "SELECT name FROM suppliers WHERE id = $1 AND store_id = $2 AND deleted_at IS NULL"
        )
        .bind(req.supplier_id)
        .bind(store_id)
        .fetch_optional(&mut *tx)
        .await?;

        let (supplier_name,) = match supplier_exists {
            Some(row) => row,
            None => {
                tx.rollback().await?;
                return Err(AppError::NotFound("Supplier not found".to_string()));
            }
        };

        // 2. Determine and validate invoice number
        let invoice_number = match req.invoice_number {
            Some(ref inv) if !inv.trim().is_empty() => inv.trim().to_string(),
            _ => {
                let today_count = PurchasesRepository::get_today_purchase_count(&mut tx, store_id).await?;
                let counter = today_count + 1;
                let date_str = Utc::now().format("%Y%m%d").to_string();
                format!("PO-{}-{:04}", date_str, counter)
            }
        };

        // Check for duplicate invoice number
        let duplicate_exists: Option<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM purchases WHERE store_id = $1 AND invoice_number = $2"
        )
        .bind(store_id)
        .bind(&invoice_number)
        .fetch_optional(&mut *tx)
        .await?;

        if duplicate_exists.is_some() {
            tx.rollback().await?;
            return Err(AppError::Conflict(format!("Purchase invoice number '{}' already exists", invoice_number)));
        }

        let status = req.status.unwrap_or_else(|| "completed".to_string());

        // 3. Sort items to prevent deadlock
        let mut req_items = req.items;
        req_items.sort_by_key(|item| item.product_id);

        let mut total_amount = Decimal::ZERO;
        let mut processed_items = Vec::new();

        // 4. Validate items and gather details
        for item in req_items {
            let product: Option<(String, String)> = sqlx::query_as(
                "SELECT name, sku FROM products WHERE id = $1 AND store_id = $2 AND deleted_at IS NULL"
            )
            .bind(item.product_id)
            .bind(store_id)
            .fetch_optional(&mut *tx)
            .await?;

            let (name, sku) = match product {
                Some(p) => p,
                None => {
                    tx.rollback().await?;
                    return Err(AppError::NotFound(format!("Product with ID '{}' not found", item.product_id)));
                }
            };

            let subtotal = item.unit_price * Decimal::from(item.quantity);
            total_amount += subtotal;

            processed_items.push((item.product_id, name, sku, item.quantity, item.unit_price, subtotal));
        }

        // 5. Create Purchase Header
        let purchase = PurchasesRepository::create_purchase(
            &mut tx,
            store_id,
            req.supplier_id,
            &invoice_number,
            total_amount,
            &status,
        )
        .await?;

        // 6. Create Purchase Items & Apply Stock Replenishment if completed
        let mut item_responses = Vec::new();
        for (prod_id, name, sku, qty, unit_price, sub) in processed_items {
            let created_item = PurchasesRepository::create_purchase_item(
                &mut tx,
                store_id,
                purchase.id,
                prod_id,
                qty,
                unit_price,
                sub,
            )
            .await?;

            if status == "completed" {
                // Update stock
                let update_res = InventoryRepository::update_product_stock(&mut tx, store_id, prod_id, qty).await?;
                if update_res.is_none() {
                    tx.rollback().await?;
                    return Err(AppError::Internal(anyhow::anyhow!("Failed to update product stock during purchase creation")));
                }

                // Record stock movement
                InventoryRepository::create_movement(
                    &mut tx,
                    store_id,
                    prod_id,
                    "purchase",
                    Some(purchase.id),
                    qty,
                    "IN",
                    Some(&format!("Received purchase order {}", invoice_number)),
                )
                .await?;
            }

            item_responses.push(PurchaseOrderItemResponse {
                id: created_item.id,
                product_id: prod_id,
                product_name: name,
                product_sku: sku,
                quantity: qty,
                unit_price,
                subtotal: sub,
            });
        }

        tx.commit().await?;

        Ok(PurchaseOrderResponse {
            id: purchase.id,
            store_id: purchase.store_id,
            supplier_id: purchase.supplier_id,
            supplier_name,
            invoice_number: purchase.invoice_number,
            total_amount: purchase.total_amount,
            status: purchase.status,
            created_at: purchase.created_at,
            updated_at: purchase.updated_at,
            items: item_responses,
        })
    }

    pub async fn get(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<PurchaseOrderResponse, AppError> {
        let purchase = PurchasesRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Purchase order not found".to_string()))?;

        let items = PurchasesRepository::get_items(pool, store_id, purchase.id).await?;

        let item_responses = items
            .into_iter()
            .map(|item| PurchaseOrderItemResponse {
                id: item.id,
                product_id: item.product_id,
                product_name: item.product_name,
                product_sku: item.product_sku,
                quantity: item.quantity,
                unit_price: item.unit_price,
                subtotal: item.subtotal,
            })
            .collect();

        Ok(PurchaseOrderResponse {
            id: purchase.id,
            store_id: purchase.store_id,
            supplier_id: purchase.supplier_id,
            supplier_name: purchase.supplier_name,
            invoice_number: purchase.invoice_number,
            total_amount: purchase.total_amount,
            status: purchase.status,
            created_at: purchase.created_at,
            updated_at: purchase.updated_at,
            items: item_responses,
        })
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        query: PageQuery,
        status: Option<String>,
        supplier_id: Option<Uuid>,
    ) -> Result<PageResult<PurchaseOrderResponse>, AppError> {
        let offset = query.offset();
        let limit = query.limit();

        let (items, total) = PurchasesRepository::list(
            pool,
            store_id,
            offset,
            limit,
            status.as_deref(),
            supplier_id,
            query.search.as_deref(),
        )
        .await?;

        let mut responses = Vec::new();
        for p in items {
            responses.push(PurchaseOrderResponse {
                id: p.id,
                store_id: p.store_id,
                supplier_id: p.supplier_id,
                supplier_name: p.supplier_name,
                invoice_number: p.invoice_number,
                total_amount: p.total_amount,
                status: p.status,
                created_at: p.created_at,
                updated_at: p.updated_at,
                items: Vec::new(), // detail lazy loaded by get
            });
        }

        Ok(PageResult::new(responses, total, query.page(), limit))
    }

    pub async fn update_status(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
        req: UpdatePurchaseStatusRequest,
    ) -> Result<PurchaseOrderResponse, AppError> {
        let mut tx = pool.begin().await?;

        // 1. Fetch current purchase state with lock
        let current_opt: Option<(String, String)> = sqlx::query_as(
            "SELECT p.invoice_number, p.status \
             FROM purchases p \
             WHERE p.id = $1 AND p.store_id = $2 FOR UPDATE"
        )
        .bind(id)
        .bind(store_id)
        .fetch_optional(&mut *tx)
        .await?;

        let (invoice_number, current_status) = match current_opt {
            Some(val) => val,
            None => {
                tx.rollback().await?;
                return Err(AppError::NotFound("Purchase order not found".to_string()));
            }
        };

        if current_status == req.status {
            tx.rollback().await?;
            return Self::get(pool, store_id, id).await;
        }

        // 2. Fetch items for stock processing
        let items: Vec<(Uuid, String, String, i32)> = sqlx::query_as(
            "SELECT pi.product_id, prod.name, prod.sku, pi.quantity FROM purchase_items pi \
             INNER JOIN products prod ON pi.product_id = prod.id \
             WHERE pi.purchase_id = $1 AND pi.store_id = $2 ORDER BY pi.product_id"
        )
        .bind(id)
        .bind(store_id)
        .fetch_all(&mut *tx)
        .await?;

        // 3. Process transitions and inventory updates
        match (current_status.as_str(), req.status.as_str()) {
            ("pending", "completed") => {
                // Stock replenishment
                for (prod_id, _name, _sku, qty) in &items {
                    let update_res = InventoryRepository::update_product_stock(&mut tx, store_id, *prod_id, *qty).await?;
                    if update_res.is_none() {
                        tx.rollback().await?;
                        return Err(AppError::Internal(anyhow::anyhow!("Failed to update product stock during status change")));
                    }

                    InventoryRepository::create_movement(
                        &mut tx,
                        store_id,
                        *prod_id,
                        "purchase",
                        Some(id),
                        *qty,
                        "IN",
                        Some(&format!("Received purchase order {}", invoice_number)),
                    )
                    .await?;
                }
            }
            ("completed", "cancelled") => {
                // Reversal
                for (prod_id, name, sku, qty) in &items {
                    let update_res = InventoryRepository::update_product_stock(&mut tx, store_id, *prod_id, -*qty).await?;
                    if update_res.is_none() {
                        tx.rollback().await?;
                        return Err(AppError::Conflict(format!(
                            "Cannot cancel purchase order. Reversing product '{}' ({}) would result in negative stock.",
                            name, sku
                        )));
                    }

                    InventoryRepository::create_movement(
                        &mut tx,
                        store_id,
                        *prod_id,
                        "purchase",
                        Some(id),
                        -*qty,
                        "OUT",
                        Some(&format!("Reversed purchase order {} due to cancellation", invoice_number)),
                    )
                    .await?;
                }
            }
            ("pending", "cancelled") => {
                // No stock impact
            }
            (curr, new) => {
                tx.rollback().await?;
                return Err(AppError::Validation(format!(
                    "Invalid status transition from '{}' to '{}'. Completed orders can only be cancelled; cancelled orders cannot be modified.",
                    curr, new
                )));
            }
        }

        // 4. Update status
        let _updated = PurchasesRepository::update_status(&mut tx, store_id, id, &req.status).await?;
        tx.commit().await?;

        // Let's just return via the standard `get` helper which returns the fully populated object.
        Self::get(pool, store_id, id).await
    }
}
