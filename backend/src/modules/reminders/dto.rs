use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ReminderSettingsDto {
    pub is_enabled: bool,
    pub delivery_mode: String,
    pub fallback_enabled: bool,
    pub fallback_delay_minutes: i32,
    pub reminder_template: Option<String>,
    pub whatsapp_configured: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateReminderSettingsRequest {
    pub is_enabled: bool,
    pub delivery_mode: String,
    pub fallback_enabled: bool,
    #[validate(range(
        min = 1,
        max = 10080,
        message = "Delay fallback harus antara 1 sampai 10080 menit"
    ))]
    pub fallback_delay_minutes: i32,
    pub reminder_template: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct ListRemindersQuery {
    pub status: Option<String>,
    pub customer_id: Option<Uuid>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct ReminderAttemptDto {
    pub id: Uuid,
    pub attempt_number: i32,
    pub http_status: Option<i32>,
    pub provider_error_code: Option<String>,
    pub error_message: Option<String>,
    pub provider_message_id: Option<String>,
    pub is_permanent_failure: bool,
    pub attempted_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ReminderJobDto {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_whatsapp_phone: Option<String>,
    pub customer_opt_in: bool,
    pub reminder_type: String,
    pub delivery_mode: String,
    pub status: String,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub manual_opened_at: Option<DateTime<Utc>>,
    pub manual_confirmed_at: Option<DateTime<Utc>>,
    pub auto_claimed_at: Option<DateTime<Utc>>,
    pub auto_sent_at: Option<DateTime<Utc>>,
    pub provider_message_id: Option<String>,
    pub attempt_count: i32,
    pub max_attempts: i32,
    pub next_retry_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    pub total_debt: i64,
    pub total_paid: i64,
    pub remaining_debt: i64,
    pub reminder_message: String,
    pub click_to_chat_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ReminderDetailDto {
    pub reminder: ReminderJobDto,
    pub transaction_ids: Vec<Uuid>,
    pub attempts: Vec<ReminderAttemptDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ManualOpenResponseDto {
    pub reminder_id: Uuid,
    pub status: String,
    pub manual_opened_at: DateTime<Utc>,
    pub click_to_chat_url: String,
    pub message: String,
    pub remaining_debt: i64,
}
