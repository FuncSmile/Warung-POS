use chrono::{DateTime, Utc};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct CustomerRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub phone: Option<String>,
    pub whatsapp_phone: Option<String>,
    pub whatsapp_opt_in: bool,
    pub whatsapp_opt_in_source: Option<String>,
    pub whatsapp_opt_in_at: Option<DateTime<Utc>>,
    pub whatsapp_opt_out_at: Option<DateTime<Utc>>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct CustomerWithBalanceRow {
    pub id: Uuid,
    pub user_id: Uuid,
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
