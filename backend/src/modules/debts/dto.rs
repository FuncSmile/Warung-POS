use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::transactions::dto::{
    PaymentRecordDto, TransactionItemDto, TransactionSummaryDto,
};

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
pub struct CustomerDebtTransactionDto {
    pub id: Uuid,
    pub transaction_number: String,
    pub customer_id: Option<Uuid>,
    pub customer_name: Option<String>,
    pub customer_whatsapp_phone: Option<String>,
    pub transaction_type: String,
    pub total_amount: i64,
    pub total_paid: i64,
    pub remaining_debt: i64,
    pub payment_status: String,
    pub transaction_status: String,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub items: Vec<TransactionItemDto>,
}

impl CustomerDebtTransactionDto {
    pub fn from_summary(
        transaction: TransactionSummaryDto,
        items: Vec<TransactionItemDto>,
    ) -> Self {
        Self {
            id: transaction.id,
            transaction_number: transaction.transaction_number,
            customer_id: transaction.customer_id,
            customer_name: transaction.customer_name,
            customer_whatsapp_phone: transaction.customer_whatsapp_phone,
            transaction_type: transaction.transaction_type,
            total_amount: transaction.total_amount,
            total_paid: transaction.total_paid,
            remaining_debt: transaction.remaining_debt,
            payment_status: transaction.payment_status,
            transaction_status: transaction.transaction_status,
            notes: transaction.notes,
            created_at: transaction.created_at,
            items,
        }
    }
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
    pub transactions: Vec<CustomerDebtTransactionDto>,
    pub payment_history: Vec<PaymentRecordDto>,
    pub click_to_chat_url: Option<String>,
    pub reminder_message: String,
}
