use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct WhatsAppSettingsDto {
    pub provider: String,
    pub is_enabled: bool,
    pub phone_number_id: Option<String>,
    pub business_account_id: Option<String>,
    /// Indicates whether an encrypted access token is stored. Token itself is NEVER exposed.
    pub has_access_token: bool,
    pub connection_status: String,
    pub notify_on_transaction: bool,
    pub notify_on_payment: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateWhatsAppSettingsRequest {
    /// `"FONNTE"` (default) or `"META_CLOUD_API"`.
    pub provider: Option<String>,
    pub is_enabled: bool,
    pub phone_number_id: Option<String>,
    pub business_account_id: Option<String>,
    /// Write-only; encrypted with AES-256-GCM before storing.
    pub access_token: Option<String>,
    pub notify_on_transaction: Option<bool>,
    pub notify_on_payment: Option<bool>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct TestWhatsAppRequest {
    #[validate(length(min = 8, message = "Nomor WhatsApp tujuan wajib diisi"))]
    pub recipient_phone: String,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TestWhatsAppResponseDto {
    pub status: String,
    pub provider_message_id: String,
    pub recipient_phone: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct ListMessagesQuery {
    pub status: Option<String>,
    pub message_type: Option<String>,
    pub customer_id: Option<Uuid>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct WhatsAppMessageLogDto {
    pub id: Uuid,
    pub customer_id: Option<Uuid>,
    pub customer_name: Option<String>,
    pub transaction_id: Option<Uuid>,
    pub reminder_job_id: Option<Uuid>,
    pub recipient_phone: String,
    pub message_type: String,
    pub delivery_method: String,
    pub template_name: Option<String>,
    pub message_content: Option<String>,
    pub status: String,
    pub provider_message_id: Option<String>,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct WebhookVerifyQuery {
    #[serde(rename = "hub.mode")]
    pub hub_mode: Option<String>,
    #[serde(rename = "hub.verify_token")]
    pub hub_verify_token: Option<String>,
    #[serde(rename = "hub.challenge")]
    pub hub_challenge: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct FonnteWebhookQuery {
    pub token: Option<String>,
}
