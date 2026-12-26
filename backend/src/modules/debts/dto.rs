use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::transactions::dto::{PaymentRecordDto, TransactionSummaryDto};

#[derive(Debug, Deserialize, Default)]
pub struct ListDebtsQuery {
    pub search: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct CustomerDebtSummaryDto {
    pub customer_id: Uuid,
    pub customer_name: String,
    pub phone: Option<String>,
    pub whatsapp_phone: Option<String>,
    pub whatsapp_opt_in: bool,
    pub total_debt: i64,
    pub total_paid: i64,
    pub remaining_debt: i64,
    pub unpaid_transaction_count: i64,
    pub oldest_unpaid_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DebtSummaryDto {
    pub total_outstanding_debt: i64,
    pub total_debt_customers: i64,
    pub total_unpaid_transactions: i64,
    pub collected_today: i64,
    pub collected_this_month: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomerDebtDetailDto {
    pub customer_id: Uuid,
    pub customer_name: String,
    pub phone: Option<String>,
    pub whatsapp_phone: Option<String>,
    pub whatsapp_opt_in: bool,
    pub total_debt: i64,
    pub total_paid: i64,
    pub remaining_debt: i64,
    pub transactions: Vec<TransactionSummaryDto>,
    pub payment_history: Vec<PaymentRecordDto>,
    pub click_to_chat_url: Option<String>,
    pub reminder_message: String,
}
