use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::modules::transactions::dto::PaymentRecordDto;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreatePaymentRequest {
    #[validate(range(
        min = 1,
        max = 10000000000000i64,
        message = "Jumlah pembayaran harus antara Rp1 sampai Rp10.000.000.000.000"
    ))]
    pub amount: i64,
    pub payment_method: Option<String>,
    pub notes: Option<String>,
}

/// Pembayaran cicilan/pelunasan utang di level pelanggan.
/// Nominal akan dialokasikan otomatis FIFO (transaksi utang terlama lebih dulu).
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateCustomerDebtPaymentRequest {
    #[validate(range(
        min = 1,
        max = 10000000000000i64,
        message = "Jumlah pembayaran harus antara Rp1 sampai Rp10.000.000.000.000"
    ))]
    pub amount: i64,
    pub payment_method: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomerDebtPaymentAllocationDto {
    pub payment: PaymentRecordDto,
    pub transaction_id: Uuid,
    pub transaction_number: String,
    pub amount: i64,
    pub total_amount: i64,
    pub total_paid: i64,
    pub remaining_debt: i64,
    pub payment_status: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomerDebtPaymentResponseDto {
    pub customer_id: Uuid,
    pub customer_name: String,
    pub amount: i64,
    pub total_debt: i64,
    pub total_paid: i64,
    pub remaining_debt: i64,
    pub payments: Vec<CustomerDebtPaymentAllocationDto>,
    pub cancelled_reminders: i64,
}

#[derive(Debug, Deserialize, Default)]
pub struct ListPaymentsQuery {
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub payment_method: Option<String>,
    pub customer_id: Option<Uuid>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PaymentAddedResponseDto {
    pub payment: PaymentRecordDto,
    pub transaction_id: Uuid,
    pub transaction_number: String,
    pub total_amount: i64,
    pub total_paid: i64,
    pub remaining_debt: i64,
    pub payment_status: String,
    pub cancelled_reminders: i64,
}
