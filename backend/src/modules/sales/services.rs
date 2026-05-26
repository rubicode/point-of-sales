use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;
use chrono::Utc;

use crate::errors::AppError;
use crate::common::pagination::{PageQuery, PageResult};
use crate::modules::sales::dtos::{SaleItemResponse, SaleRequest, SaleResponse};
use crate::modules::sales::repositories::SalesRepository;
use crate::modules::inventory::repositories::InventoryRepository;

pub struct SalesService;

impl SalesService {
    pub async fn checkout(
        pool: &PgPool,
        store_id: Uuid,
        cashier_id: Uuid,
        req: SaleRequest,
    ) -> Result<SaleResponse, AppError> {
        if req.items.is_empty() {
            return Err(AppError::Validation("Cart cannot be empty".to_string()));
        }

        // Start transaction
        let mut tx = pool.begin().await?;

        // 1. Generate Invoice Number inside transaction
        let today_count = SalesRepository::get_today_invoice_count(&mut tx, store_id).await?;
        let counter = today_count + 1;
        let date_str = Utc::now().format("%Y%m%d").to_string();
        let invoice_number = format!("INV-{}-{:04}", date_str, counter);

        // 2. Sort item requests by product_id to prevent deadlock when acquiring locks
        let mut sorted_items = req.items;
        sorted_items.sort_by_key(|item| item.product_id);

        let mut calculated_subtotal = Decimal::ZERO;
        let mut items_to_create = Vec::new();

        // 3. Process products & acquire row-level locks
        for item in sorted_items {
            let product_opt: Option<(String, String, Decimal, i32, bool)> = sqlx::query_as(
                "SELECT name, sku, selling_price, stock, is_active FROM products \
                 WHERE id = $1 AND store_id = $2 AND deleted_at IS NULL FOR UPDATE"
            )
            .bind(item.product_id)
            .bind(store_id)
            .fetch_optional(&mut *tx)
            .await?;

            let (name, sku, selling_price, stock, is_active) = match product_opt {
                Some(prod) => prod,
                None => {
                    tx.rollback().await?;
                    return Err(AppError::NotFound(format!("Product with ID '{}' not found", item.product_id)));
                }
            };

            if !is_active {
                tx.rollback().await?;
                return Err(AppError::Conflict(format!("Product '{}' ({}) is currently inactive", name, sku)));
            }

            if stock < item.quantity {
                tx.rollback().await?;
                return Err(AppError::Conflict(format!(
                    "Insufficient stock for product '{}' (SKU: {}). Available: {}, Requested: {}", 
                    name, sku, stock, item.quantity
                )));
            }

            // Calculate item totals
            let item_subtotal = selling_price * Decimal::from(item.quantity);
            calculated_subtotal += item_subtotal;

            items_to_create.push((
                item.product_id,
                name,
                sku,
                item.quantity,
                selling_price,
                item_subtotal,
            ));
        }

        // 4. Financial Calculations
        let discount = req.discount_amount.unwrap_or(Decimal::ZERO);
        if discount < Decimal::ZERO {
            tx.rollback().await?;
            return Err(AppError::Validation("Discount amount cannot be negative".to_string()));
        }

        let grand_total = (calculated_subtotal - discount).max(Decimal::ZERO);
        
        if req.payment_amount < grand_total {
            tx.rollback().await?;
            return Err(AppError::Validation(format!(
                "Insufficient payment. Grand total is {}, but payment was {}",
                grand_total, req.payment_amount
            )));
        }

        let change = req.payment_amount - grand_total;

        // 5. Create Sale Header
        let sale = SalesRepository::create_sale(
            &mut tx,
            store_id,
            cashier_id,
            &invoice_number,
            calculated_subtotal,
            discount,
            grand_total,
            req.payment_amount,
            change,
        )
        .await?;

        // 6. Create Sale Items & Stock Movements
        let mut response_items = Vec::new();
        for (prod_id, name, sku, qty, unit_price, sub) in items_to_create {
            // Write sale item details
            let created_item = SalesRepository::create_sale_item(
                &mut tx,
                store_id,
                sale.id,
                prod_id,
                qty,
                unit_price,
                sub,
            )
            .await?;

            // Deduct stock from products table
            sqlx::query(
                "UPDATE products SET stock = stock - $1, updated_at = CURRENT_TIMESTAMP WHERE id = $2 AND store_id = $3"
            )
            .bind(qty)
            .bind(prod_id)
            .bind(store_id)
            .execute(&mut *tx)
            .await?;

            // Record stock movement audit log
            InventoryRepository::create_movement(
                &mut tx,
                store_id,
                prod_id,
                "sale",
                Some(sale.id),
                -qty,
                "OUT",
                Some(&format!("POS checkout sale {}", invoice_number)),
            )
            .await?;

            response_items.push(SaleItemResponse {
                id: created_item.id,
                product_id: prod_id,
                product_name: name,
                product_sku: sku,
                quantity: qty,
                unit_price,
                subtotal: sub,
            });
        }

        // Commit transaction
        tx.commit().await?;

        // Fetch cashier name
        let cashier_name: (String,) = sqlx::query_as("SELECT name FROM users WHERE id = $1")
            .bind(cashier_id)
            .fetch_one(pool)
            .await?;

        Ok(SaleResponse {
            id: sale.id,
            store_id: sale.store_id,
            cashier_id: sale.cashier_id,
            cashier_name: cashier_name.0,
            invoice_number: sale.invoice_number,
            subtotal: sale.subtotal,
            discount_amount: sale.discount_amount,
            grand_total: sale.grand_total,
            payment_amount: sale.payment_amount,
            change_amount: sale.change_amount,
            created_at: sale.created_at,
            items: response_items,
        })
    }

    pub async fn get(
        pool: &PgPool,
        store_id: Uuid,
        id: Uuid,
    ) -> Result<SaleResponse, AppError> {
        let sale = SalesRepository::get_by_id(pool, store_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Sale invoice not found".to_string()))?;

        let items = SalesRepository::get_sale_items(pool, store_id, sale.id).await?;
        
        let response_items = items
            .into_iter()
            .map(|item| SaleItemResponse {
                id: item.id,
                product_id: item.product_id,
                product_name: item.product_name,
                product_sku: item.product_sku,
                quantity: item.quantity,
                unit_price: item.unit_price,
                subtotal: item.subtotal,
            })
            .collect();

        Ok(SaleResponse {
            id: sale.id,
            store_id: sale.store_id,
            cashier_id: sale.cashier_id,
            cashier_name: sale.cashier_name,
            invoice_number: sale.invoice_number,
            subtotal: sale.subtotal,
            discount_amount: sale.discount_amount,
            grand_total: sale.grand_total,
            payment_amount: sale.payment_amount,
            change_amount: sale.change_amount,
            created_at: sale.created_at,
            items: response_items,
        })
    }

    pub async fn list(
        pool: &PgPool,
        store_id: Uuid,
        query: PageQuery,
    ) -> Result<PageResult<SaleResponse>, AppError> {
        let offset = query.offset();
        let limit = query.limit();
        let (items, total) = SalesRepository::list(pool, store_id, offset, limit, query.search.as_deref()).await?;
        
        let mut responses = Vec::new();
        for sale in items {
            // To keep list load speeds high, list returns empty items or we can lazy load them. 
            // In a dashboard overview list, we don't necessarily need detailed products inside the array, 
            // but let's fulfill SaleResponse contract with empty items, or fetch them if needed. 
            // Standard POS practice: list view loads head receipt meta, clicking loads details.
            responses.push(SaleResponse {
                id: sale.id,
                store_id: sale.store_id,
                cashier_id: sale.cashier_id,
                cashier_name: sale.cashier_name,
                invoice_number: sale.invoice_number,
                subtotal: sale.subtotal,
                discount_amount: sale.discount_amount,
                grand_total: sale.grand_total,
                payment_amount: sale.payment_amount,
                change_amount: sale.change_amount,
                created_at: sale.created_at,
                items: Vec::new(),
            });
        }

        Ok(PageResult::new(responses, total, query.page(), limit))
    }
}
