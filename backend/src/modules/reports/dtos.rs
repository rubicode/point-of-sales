use serde::{Deserialize, Serialize};
use rust_decimal::Decimal;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct TopProductDto {
    pub name: String,
    pub sku: String,
    pub qty: i64,
    pub revenue: Decimal,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DailySalesDto {
    pub date: String, // Format "YYYY-MM-DD"
    pub total: Decimal,
    pub count: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CategoryExpenseDto {
    pub category: String,
    pub total: Decimal,
}

#[derive(Debug, Serialize)]
pub struct DashboardReportResponse {
    pub today_sales: Decimal,
    pub today_transactions: i64,
    
    pub month_sales: Decimal,
    pub month_transactions: i64,

    pub today_expenses: Decimal,
    pub month_expenses: Decimal,

    pub top_products: Vec<TopProductDto>,
    pub daily_sales: Vec<DailySalesDto>,
    pub category_expenses: Vec<CategoryExpenseDto>,
}

#[derive(Debug, Deserialize)]
pub struct TransactionReportQuery {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct TransactionReportItemDetail {
    pub product_name: String,
    pub product_sku: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub subtotal: Decimal,
}

#[derive(Debug, Serialize)]
pub struct TransactionReportItem {
    pub id: Uuid,
    pub invoice_number: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub cashier_name: String,
    pub subtotal: Decimal,
    pub discount_amount: Decimal,
    pub grand_total: Decimal,
    pub payment_amount: Decimal,
    pub change_amount: Decimal,
    pub items: Vec<TransactionReportItemDetail>,
}

#[derive(Debug, Serialize)]
pub struct TransactionReportResponse {
    pub total_sales: Decimal,
    pub total_transactions: i64,
    pub total_discount: Decimal,
    pub transactions: Vec<TransactionReportItem>,
}
