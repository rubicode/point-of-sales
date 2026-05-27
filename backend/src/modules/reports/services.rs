use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;

use crate::errors::AppError;
use crate::modules::reports::dtos::{
    CategoryExpenseDto, DailySalesDto, DashboardReportResponse, TopProductDto,
    TransactionReportItem, TransactionReportItemDetail, TransactionReportResponse,
};

pub struct ReportsService;

impl ReportsService {
    pub async fn get_dashboard_report(
        pool: &PgPool,
        store_id: Uuid,
    ) -> Result<DashboardReportResponse, AppError> {
        // Run all queries concurrently to optimize dashboard response times
        let today_sales_fut = sqlx::query_as::<_, (Option<Decimal>, i64)>(
            "SELECT SUM(grand_total), COUNT(*) \
             FROM sales \
             WHERE store_id = $1 AND created_at >= CURRENT_DATE"
        )
        .bind(store_id)
        .fetch_one(pool);

        let month_sales_fut = sqlx::query_as::<_, (Option<Decimal>, i64)>(
            "SELECT SUM(grand_total), COUNT(*) \
             FROM sales \
             WHERE store_id = $1 AND created_at >= DATE_TRUNC('month', CURRENT_DATE)"
        )
        .bind(store_id)
        .fetch_one(pool);

        let today_expenses_fut = sqlx::query_as::<_, (Option<Decimal>,)>(
            "SELECT SUM(amount) \
             FROM expenses \
             WHERE store_id = $1 AND expense_date = CURRENT_DATE"
        )
        .bind(store_id)
        .fetch_one(pool);

        let month_expenses_fut = sqlx::query_as::<_, (Option<Decimal>,)>(
            "SELECT SUM(amount) \
             FROM expenses \
             WHERE store_id = $1 AND expense_date >= DATE_TRUNC('month', CURRENT_DATE)"
        )
        .bind(store_id)
        .fetch_one(pool);

        let top_products_fut = sqlx::query_as::<_, TopProductDto>(
            "SELECT p.name, p.sku, COALESCE(SUM(si.quantity), 0) as qty, COALESCE(SUM(si.subtotal), 0) as revenue \
             FROM sale_items si \
             INNER JOIN products p ON si.product_id = p.id \
             WHERE si.store_id = $1 AND si.created_at >= DATE_TRUNC('month', CURRENT_DATE) \
             GROUP BY p.id, p.name, p.sku \
             ORDER BY qty DESC \
             LIMIT 5"
        )
        .bind(store_id)
        .fetch_all(pool);

        let daily_sales_fut = sqlx::query_as::<_, DailySalesDto>(
            "SELECT TO_CHAR(created_at, 'YYYY-MM-DD') as date, SUM(grand_total) as total, COUNT(*) as count \
             FROM sales \
             WHERE store_id = $1 AND created_at >= CURRENT_DATE - INTERVAL '30 days' \
             GROUP BY TO_CHAR(created_at, 'YYYY-MM-DD') \
             ORDER BY date ASC"
        )
        .bind(store_id)
        .fetch_all(pool);

        let category_expenses_fut = sqlx::query_as::<_, CategoryExpenseDto>(
            "SELECT category, SUM(amount) as total \
             FROM expenses \
             WHERE store_id = $1 AND expense_date >= DATE_TRUNC('month', CURRENT_DATE) \
             GROUP BY category \
             ORDER BY total DESC"
        )
        .bind(store_id)
        .fetch_all(pool);

        let (
            today_sales_row,
            month_sales_row,
            today_expenses_row,
            month_expenses_row,
            top_products,
            daily_sales,
            category_expenses,
        ) = tokio::try_join!(
            today_sales_fut,
            month_sales_fut,
            today_expenses_fut,
            month_expenses_fut,
            top_products_fut,
            daily_sales_fut,
            category_expenses_fut,
        )?;

        Ok(DashboardReportResponse {
            today_sales: today_sales_row.0.unwrap_or(Decimal::ZERO),
            today_transactions: today_sales_row.1,
            month_sales: month_sales_row.0.unwrap_or(Decimal::ZERO),
            month_transactions: month_sales_row.1,
            today_expenses: today_expenses_row.0.unwrap_or(Decimal::ZERO),
            month_expenses: month_expenses_row.0.unwrap_or(Decimal::ZERO),
            top_products,
            daily_sales,
            category_expenses,
        })
    }

    pub async fn get_transaction_report(
        pool: &PgPool,
        store_id: Uuid,
        start_date: Option<String>,
        end_date: Option<String>,
    ) -> Result<TransactionReportResponse, AppError> {
        let parsed_start = start_date
            .as_ref()
            .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            .map(|d| d.and_hms_opt(0, 0, 0).unwrap())
            .unwrap_or_else(|| (chrono::Utc::now() - chrono::Duration::days(30)).naive_utc());

        let parsed_end = end_date
            .as_ref()
            .and_then(|e| chrono::NaiveDate::parse_from_str(e, "%Y-%m-%d").ok())
            .map(|d| d.and_hms_opt(23, 59, 59).unwrap())
            .unwrap_or_else(|| chrono::Utc::now().naive_utc());

        let start_dt = chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(parsed_start, chrono::Utc);
        let end_dt = chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(parsed_end, chrono::Utc);

        let sales_rows: Vec<crate::modules::sales::models::SaleWithCashier> = sqlx::query_as(
            "SELECT s.*, u.name as cashier_name \
             FROM sales s \
             JOIN users u ON s.cashier_id = u.id \
             WHERE s.store_id = $1 AND s.created_at >= $2 AND s.created_at <= $3 \
             ORDER BY s.created_at DESC"
        )
        .bind(store_id)
        .bind(start_dt)
        .bind(end_dt)
        .fetch_all(pool)
        .await?;

        let mut transactions = Vec::new();
        let mut total_sales = Decimal::ZERO;
        let mut total_discount = Decimal::ZERO;

        for sale in sales_rows {
            total_sales += sale.grand_total;
            total_discount += sale.discount_amount;

            let items: Vec<TransactionReportItemDetail> = sqlx::query_as(
                "SELECT p.name as product_name, p.sku as product_sku, si.quantity, si.unit_price, si.subtotal \
                 FROM sale_items si \
                 JOIN products p ON si.product_id = p.id \
                 WHERE si.sale_id = $1 AND si.store_id = $2"
            )
            .bind(sale.id)
            .bind(store_id)
            .fetch_all(pool)
            .await?;

            transactions.push(TransactionReportItem {
                id: sale.id,
                invoice_number: sale.invoice_number,
                created_at: sale.created_at,
                cashier_name: sale.cashier_name,
                subtotal: sale.subtotal,
                discount_amount: sale.discount_amount,
                grand_total: sale.grand_total,
                payment_amount: sale.payment_amount,
                change_amount: sale.change_amount,
                items,
            });
        }

        let total_transactions = transactions.len() as i64;

        Ok(TransactionReportResponse {
            total_sales,
            total_transactions,
            total_discount,
            transactions,
        })
    }
}
