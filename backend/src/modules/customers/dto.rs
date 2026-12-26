use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateCustomerRequest {
    #[validate(length(min = 1, max = 150, message = "Nama pelanggan wajib diisi"))]
    pub name: String,
    pub phone: Option<String>,
    pub whatsapp_phone: Option<String>,
    pub whatsapp_opt_in: Option<bool>,
    pub whatsapp_opt_in_source: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateCustomerRequest {
    #[validate(length(min = 1, max = 150, message = "Nama pelanggan tidak boleh kosong"))]
    pub name: Option<String>,
    pub phone: Option<Option<String>>,
    pub whatsapp_phone: Option<Option<String>>,
    pub whatsapp_opt_in: Option<bool>,
    pub whatsapp_opt_in_source: Option<Option<String>>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
pub struct ListCustomersQuery {
    pub search: Option<String>,
    pub is_active: Option<bool>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomerDto {
    pub id: Uuid,
    pub name: String,
    pub phone: Option<String>,
    pub whatsapp_phone: Option<String>,
    pub whatsapp_opt_in: bool,
    pub whatsapp_opt_in_source: Option<String>,
    pub whatsapp_opt_in_at: Option<DateTime<Utc>>,
    pub whatsapp_opt_out_at: Option<DateTime<Utc>>,
    pub is_active: bool,
    pub remaining_debt: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomerBalanceDto {
    pub customer_id: Uuid,
    pub total_debt: i64,
    pub total_paid: i64,
    pub remaining_debt: i64,
    pub unpaid_transaction_count: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DeleteCustomerResultDto {
    pub id: Uuid,
    pub deleted: bool,
    pub archived: bool,
}
