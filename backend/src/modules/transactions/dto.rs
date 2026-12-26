use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct TransactionItemInput {
    pub product_id: Uuid,
    #[validate(range(min = 1, max = 100000, message = "Kuantitas harus lebih dari nol"))]
    pub quantity: i32,
}

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct CreateTransactionRequest {
    pub customer_id: Option<Uuid>,
    pub transaction_type: String,
    #[validate(length(min = 1, message = "Minimal satu produk harus dipilih"))]
    pub items: Vec<TransactionItemInput>,
    #[validate(range(
        min = 0,
        max = 10000000000000i64,
        message = "Pembayaran awal harus antara Rp0 sampai Rp10.000.000.000.000"
    ))]
    pub initial_payment: Option<i64>,
    pub payment_method: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct VoidTransactionRequest {
    #[validate(length(min = 1, max = 500, message = "Alasan pembatalan wajib diisi"))]
    pub reason: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct ListTransactionsQuery {
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub transaction_type: Option<String>,
    pub payment_status: Option<String>,
    pub transaction_status: Option<String>,
    pub customer_id: Option<Uuid>,
    pub search: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct TransactionSummaryDto {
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
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct TransactionItemDto {
    pub id: Uuid,
    pub product_id: Option<Uuid>,
    pub product_name: String,
    pub quantity: i32,
    pub unit_price: i64,
    pub subtotal: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct PaymentRecordDto {
    pub id: Uuid,
    pub transaction_id: Uuid,
    pub transaction_number: Option<String>,
    pub customer_name: Option<String>,
    pub amount: i64,
    pub payment_method: String,
    pub notes: Option<String>,
    pub paid_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct PaymentAdjustmentDto {
    pub id: Uuid,
    pub transaction_id: Uuid,
    pub adjustment_type: String,
    pub amount: i64,
    pub reason: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TransactionDetailDto {
    pub id: Uuid,
    pub transaction_number: String,
    pub customer_id: Option<Uuid>,
    pub customer_name: Option<String>,
    pub customer_whatsapp_phone: Option<String>,
    pub transaction_type: String,
    pub total_amount: i64,
    pub total_paid: i64,
    pub remaining_debt: i64,
    pub change_amount: i64,
    pub payment_status: String,
    pub transaction_status: String,
    pub notes: Option<String>,
    pub void_reason: Option<String>,
    pub voided_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub items: Vec<TransactionItemDto>,
    pub payments: Vec<PaymentRecordDto>,
    pub adjustments: Vec<PaymentAdjustmentDto>,
}
