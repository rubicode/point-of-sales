use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;
use rust_decimal::Decimal;
use chrono::{DateTime, NaiveDate, Utc};

#[derive(Debug, Deserialize, Validate)]
pub struct ExpenseRequest {
    #[validate(custom(function = "validate_category"))]
    pub category: String, // 'utility', 'rent', 'salary', 'other'

    #[validate(custom(function = "validate_amount"))]
    pub amount: Decimal,

    pub description: Option<String>,

    pub expense_date: NaiveDate,
}

fn validate_category(val: &str) -> Result<(), validator::ValidationError> {
    match val {
        "utility" | "rent" | "salary" | "other" => Ok(()),
        _ => Err(validator::ValidationError::new("invalid_expense_category")),
    }
}

fn validate_amount(val: &Decimal) -> Result<(), validator::ValidationError> {
    if *val <= Decimal::ZERO {
        return Err(validator::ValidationError::new("amount_must_be_positive"));
    }
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct ExpenseResponse {
    pub id: Uuid,
    pub store_id: Uuid,
    pub category: String,
    pub amount: Decimal,
    pub description: Option<String>,
    pub expense_date: NaiveDate,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
