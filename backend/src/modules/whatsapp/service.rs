use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    config::AppConfig,
    infrastructure::{
        error::{AppError, AppResult},
        phone::normalize_e164,
        response::{normalize_pagination, PaginationMeta},
        security::{decrypt_secret, encrypt_secret, sha256_hex, verify_webhook_signature},
    },
    modules::{
        auth::repository::write_audit_log,
        whatsapp::{
            dto::{
                ListMessagesQuery, TestWhatsAppRequest, TestWhatsAppResponseDto,
                UpdateWhatsAppSettingsRequest, WhatsAppMessageLogDto, WhatsAppSettingsDto,
            },
            provider::{ProviderSendRequest, WhatsAppProvider},
        },
    },
};

#[derive(Debug, Clone, FromRow)]
pub struct WhatsAppSettingsRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub provider: String,
    pub is_enabled: bool,
    pub phone_number_id: Option<String>,
    pub business_account_id: Option<String>,
    pub encrypted_access_token: Option<String>,
    pub connection_status: String,
    pub notify_on_transaction: bool,
    pub notify_on_payment: bool,
    pub updated_at: DateTime<Utc>,
}

pub fn validate_provider(raw: &str) -> AppResult<&'static str> {
    match raw.trim().to_uppercase().as_str() {
        "FONNTE" => Ok("FONNTE"),
        "META_CLOUD_API" => Ok("META_CLOUD_API"),
        _ => Err(AppError::unprocessable(
            "INVALID_WHATSAPP_PROVIDER",
            "Provider WhatsApp tidak valid (FONNTE atau META_CLOUD_API)",
        )),
    }
}

pub fn delivery_method_for_provider(provider: &str) -> &'static str {
    match provider.trim().to_uppercase().as_str() {
        "META_CLOUD_API" => "CLOUD_API",
        _ => "FONNTE",
    }
}

pub async fn get_settings_row(
    pool: &PgPool,
    user_id: Uuid,
) -> AppResult<Option<WhatsAppSettingsRow>> {
    let row = sqlx::query_as::<_, WhatsAppSettingsRow>(
        "SELECT id, user_id, provider, is_enabled, phone_number_id, business_account_id,
                encrypted_access_token, connection_status, notify_on_transaction,
                notify_on_payment, updated_at
         FROM whatsapp_settings WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn get_settings(pool: &PgPool, user_id: Uuid) -> AppResult<WhatsAppSettingsDto> {
    if let Some(row) = get_settings_row(pool, user_id).await? {
        return Ok(WhatsAppSettingsDto {
            provider: row.provider,
            is_enabled: row.is_enabled,
            phone_number_id: row.phone_number_id,
            business_account_id: row.business_account_id,
            has_access_token: row
                .encrypted_access_token
                .as_deref()
                .map(|s| !s.is_empty())
                .unwrap_or(false),
            connection_status: row.connection_status,
            notify_on_transaction: row.notify_on_transaction,
            notify_on_payment: row.notify_on_payment,
            updated_at: row.updated_at,
        });
    }

    Ok(WhatsAppSettingsDto {
        provider: "FONNTE".to_string(),
        is_enabled: false,
        phone_number_id: None,
        business_account_id: None,
        has_access_token: false,
        connection_status: "NOT_CONNECTED".to_string(),
        notify_on_transaction: false,
        notify_on_payment: false,
        updated_at: Utc::now(),
    })
}

pub async fn update_settings(
    pool: &PgPool,
    config: &AppConfig,
    user_id: Uuid,
    req: UpdateWhatsAppSettingsRequest,
) -> AppResult<WhatsAppSettingsDto> {
    let existing = get_settings_row(pool, user_id).await?;

    let provider = match req.provider.as_deref().filter(|s| !s.trim().is_empty()) {
        Some(p) => validate_provider(p)?,
        None => existing
            .as_ref()
            .and_then(|e| validate_provider(&e.provider).ok())
            .or_else(|| validate_provider(&config.whatsapp_default_provider).ok())
            .unwrap_or("FONNTE"),
    };

    let phone_number_id = req
        .phone_number_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| existing.as_ref().and_then(|e| e.phone_number_id.clone()));

    let business_account_id = req
        .business_account_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            existing
                .as_ref()
                .and_then(|e| e.business_account_id.clone())
        });

    let encrypted_access_token = match req.access_token.as_deref().map(str::trim) {
        Some(raw) if !raw.is_empty() => Some(encrypt_secret(raw, &config.token_encryption_key)?),
        _ => existing
            .as_ref()
            .and_then(|e| e.encrypted_access_token.clone()),
    };

    let has_token = encrypted_access_token
        .as_deref()
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    let has_creds = if provider == "FONNTE" {
        has_token
    } else {
        phone_number_id.is_some() && has_token
    };

    if req.is_enabled && !has_creds {
        let msg = if provider == "FONNTE" {
            "Device Token Fonnte wajib diisi untuk mengaktifkan pengiriman WhatsApp"
        } else {
            "Phone Number ID dan Access Token wajib diisi untuk mengaktifkan WhatsApp Cloud API"
        };
        return Err(AppError::unprocessable(
            "WHATSAPP_CREDENTIALS_REQUIRED",
            msg,
        ));
    }

    let connection_status = if req.is_enabled && has_creds {
        "CONNECTED"
    } else {
        "NOT_CONNECTED"
    };
    let notify_on_transaction = req.notify_on_transaction.unwrap_or_else(|| {
        existing
            .as_ref()
            .map(|e| e.notify_on_transaction)
            .unwrap_or(false)
    });
    let notify_on_payment = req.notify_on_payment.unwrap_or_else(|| {
        existing
            .as_ref()
            .map(|e| e.notify_on_payment)
            .unwrap_or(false)
    });

    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO whatsapp_settings (
            id, user_id, provider, is_enabled, phone_number_id, business_account_id,
            encrypted_access_token, connection_status, notify_on_transaction,
            notify_on_payment, updated_at
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, NOW())
         ON CONFLICT (user_id) DO UPDATE SET
            provider = EXCLUDED.provider,
            is_enabled = EXCLUDED.is_enabled,
            phone_number_id = EXCLUDED.phone_number_id,
            business_account_id = EXCLUDED.business_account_id,
            encrypted_access_token = EXCLUDED.encrypted_access_token,
            connection_status = EXCLUDED.connection_status,
            notify_on_transaction = EXCLUDED.notify_on_transaction,
            notify_on_payment = EXCLUDED.notify_on_payment,
            updated_at = NOW()",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(provider)
    .bind(req.is_enabled)
    .bind(&phone_number_id)
    .bind(&business_account_id)
    .bind(&encrypted_access_token)
    .bind(connection_status)
    .bind(notify_on_transaction)
    .bind(notify_on_payment)
    .execute(&mut *tx)
    .await?;

    // Audit without ever logging the access token.
    write_audit_log(
        &mut *tx,
        user_id,
        "WHATSAPP_SETTINGS_UPDATED",
        "whatsapp_settings",
        None,
        json!({
            "provider": provider,
            "is_enabled": req.is_enabled,
            "connection_status": connection_status,
            "notify_on_transaction": notify_on_transaction,
            "notify_on_payment": notify_on_payment,
            "token_updated": req.access_token.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false),
        }),
    )
    .await?;
    tx.commit().await?;

    get_settings(pool, user_id).await
}

pub async fn is_cloud_api_configured(pool: &PgPool, user_id: Uuid) -> AppResult<bool> {
    let row = get_settings_row(pool, user_id).await?;
    Ok(row
        .map(|r| {
            let has_token = r
                .encrypted_access_token
                .as_deref()
                .map(|s| !s.is_empty())
                .unwrap_or(false);
            if r.provider.eq_ignore_ascii_case("FONNTE") {
                r.is_enabled && has_token
            } else {
                r.is_enabled
                    && has_token
                    && r.phone_number_id
                        .as_deref()
                        .map(|s| !s.is_empty())
                        .unwrap_or(false)
            }
        })
        .unwrap_or(false))
}

pub async fn send_test_message(
    pool: &PgPool,
    config: &AppConfig,
    provider: &dyn WhatsAppProvider,
    user_id: Uuid,
    req: TestWhatsAppRequest,
) -> AppResult<TestWhatsAppResponseDto> {
    let settings = get_settings_row(pool, user_id).await?.ok_or_else(|| {
        AppError::unprocessable(
            "WHATSAPP_NOT_CONFIGURED",
            "Konfigurasi WhatsApp belum diatur",
        )
    })?;

    let is_fonnte = settings.provider.eq_ignore_ascii_case("FONNTE");
    let Some(enc_token) = settings.encrypted_access_token.filter(|s| !s.is_empty()) else {
        return Err(AppError::unprocessable(
            "WHATSAPP_NOT_CONFIGURED",
            if is_fonnte {
                "Device Token Fonnte wajib dikonfigurasi"
            } else {
                "Phone Number ID dan Access Token wajib dikonfigurasi"
            },
        ));
    };

    let phone_number_id = if is_fonnte {
        settings.phone_number_id.unwrap_or_default()
    } else {
        match settings.phone_number_id.filter(|s| !s.is_empty()) {
            Some(pid) => pid,
            None => {
                return Err(AppError::unprocessable(
                    "WHATSAPP_NOT_CONFIGURED",
                    "Phone Number ID dan Access Token wajib dikonfigurasi",
                ));
            }
        }
    };

    let access_token = decrypt_secret(&enc_token, &config.token_encryption_key)?;
    let recipient = normalize_e164(&req.recipient_phone)?;
    let delivery_method = delivery_method_for_provider(&settings.provider);
    let text = req
        .message
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Halo! Ini adalah pesan uji koneksi dari WarungPOS.")
        .to_string();

    let send_res = provider
        .send_message(ProviderSendRequest {
            provider_type: settings.provider.clone(),
            phone_number_id,
            access_token,
            recipient_phone: recipient.clone(),
            template_name: None,
            template_params: vec![],
            text_body: text.clone(),
        })
        .await;

    match send_res {
        Ok(ok) => {
            sqlx::query(
                "INSERT INTO whatsapp_message_logs (
                    id, user_id, recipient_phone, message_type, delivery_method,
                    message_content, status, provider_message_id
                 ) VALUES ($1, $2, $3, 'TEST', $4, $5, 'AUTO_SENT', $6)",
            )
            .bind(Uuid::new_v4())
            .bind(user_id)
            .bind(&recipient)
            .bind(delivery_method)
            .bind(&text)
            .bind(&ok.message_id)
            .execute(pool)
            .await?;

            sqlx::query(
                "UPDATE whatsapp_settings SET connection_status = 'CONNECTED', updated_at = NOW()
                 WHERE user_id = $1",
            )
            .bind(user_id)
            .execute(pool)
            .await?;

            Ok(TestWhatsAppResponseDto {
                status: "AUTO_SENT".to_string(),
                provider_message_id: ok.message_id,
                recipient_phone: recipient,
            })
        }
        Err(err) => {
            sqlx::query(
                "INSERT INTO whatsapp_message_logs (
                    id, user_id, recipient_phone, message_type, delivery_method,
                    message_content, status, error_message
                 ) VALUES ($1, $2, $3, 'TEST', $4, $5, 'FAILED', $6)",
            )
            .bind(Uuid::new_v4())
            .bind(user_id)
            .bind(&recipient)
            .bind(delivery_method)
            .bind(&text)
            .bind(&err.message)
            .execute(pool)
            .await?;

            sqlx::query(
                "UPDATE whatsapp_settings SET connection_status = 'ERROR', updated_at = NOW()
                 WHERE user_id = $1",
            )
            .bind(user_id)
            .execute(pool)
            .await?;

            Err(AppError::unprocessable(
                "WHATSAPP_SEND_FAILED",
                format!("Gagal mengirim pesan uji WhatsApp: {}", err.message),
            ))
        }
    }
}

pub async fn list_messages(
    pool: &PgPool,
    user_id: Uuid,
    query: ListMessagesQuery,
) -> AppResult<(Vec<WhatsAppMessageLogDto>, PaginationMeta)> {
    let (page, per_page, offset) = normalize_pagination(query.page, query.per_page);

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM whatsapp_message_logs
         WHERE user_id = $1
           AND ($2::TEXT IS NULL OR status = UPPER($2))
           AND ($3::TEXT IS NULL OR message_type = UPPER($3))
           AND ($4::UUID IS NULL OR customer_id = $4)",
    )
    .bind(user_id)
    .bind(&query.status)
    .bind(&query.message_type)
    .bind(query.customer_id)
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as::<_, WhatsAppMessageLogDto>(
        "SELECT l.id, l.customer_id, c.name AS customer_name, l.transaction_id,
                l.reminder_job_id, l.recipient_phone, l.message_type, l.delivery_method,
                l.template_name, l.message_content, l.status, l.provider_message_id,
                l.error_message, l.created_at, l.updated_at
         FROM whatsapp_message_logs l
         LEFT JOIN customers c ON c.id = l.customer_id AND c.user_id = l.user_id
         WHERE l.user_id = $1
           AND ($2::TEXT IS NULL OR l.status = UPPER($2))
           AND ($3::TEXT IS NULL OR l.message_type = UPPER($3))
           AND ($4::UUID IS NULL OR l.customer_id = $4)
         ORDER BY l.created_at DESC
         LIMIT $5 OFFSET $6",
    )
    .bind(user_id)
    .bind(&query.status)
    .bind(&query.message_type)
    .bind(query.customer_id)
    .bind(per_page)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok((rows, PaginationMeta::new(page, per_page, total.0)))
}

#[derive(Debug, Clone)]
pub struct WebhookProcessSummary {
    pub processed: usize,
    pub duplicates: usize,
}

fn status_rank(s: &str) -> i32 {
    match s {
        "PENDING" => 0,
        "AUTO_SENT" => 1,
        "DELIVERED" => 2,
        "READ" => 3,
        "FAILED" => 1,
        _ => -1,
    }
}

async fn apply_message_status_event(
    pool: &PgPool,
    dedup_key: &str,
    provider_msg_id: &str,
    mapped_status: &str,
    err_msg: Option<&str>,
    raw_event: &Value,
) -> AppResult<bool> {
    let mut tx = pool.begin().await?;
    let inserted = sqlx::query(
        "INSERT INTO whatsapp_message_events (
            id, event_dedup_key, provider_message_id, event_type, event_payload
         ) VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (event_dedup_key) DO NOTHING",
    )
    .bind(Uuid::new_v4())
    .bind(dedup_key)
    .bind(provider_msg_id)
    .bind(mapped_status)
    .bind(raw_event)
    .execute(&mut *tx)
    .await?;

    if inserted.rows_affected() == 0 {
        tx.commit().await?;
        return Ok(false);
    }

    let new_rank = status_rank(mapped_status);

    // Monotonically update whatsapp_message_logs (never downgrade READ -> DELIVERED).
    if let Some((log_id, cur_status)) = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT id, status FROM whatsapp_message_logs
         WHERE provider_message_id = $1 FOR UPDATE",
    )
    .bind(provider_msg_id)
    .fetch_optional(&mut *tx)
    .await?
    {
        if new_rank > status_rank(&cur_status)
            || (mapped_status == "FAILED" && cur_status == "AUTO_SENT")
        {
            sqlx::query(
                "UPDATE whatsapp_message_logs
                 SET status = $1,
                     error_message = COALESCE($2, error_message),
                     updated_at = NOW()
                 WHERE id = $3",
            )
            .bind(mapped_status)
            .bind(err_msg)
            .bind(log_id)
            .execute(&mut *tx)
            .await?;
        }
    }

    // Monotonically update matching reminder_jobs status.
    if let Some((job_id, cur_status)) = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT id, status FROM reminder_jobs
         WHERE provider_message_id = $1 FOR UPDATE",
    )
    .bind(provider_msg_id)
    .fetch_optional(&mut *tx)
    .await?
    {
        if new_rank > status_rank(&cur_status)
            || (mapped_status == "FAILED" && cur_status == "AUTO_SENT")
        {
            sqlx::query(
                "UPDATE reminder_jobs
                 SET status = $1,
                     error_message = COALESCE($2, error_message),
                     updated_at = NOW()
                 WHERE id = $3",
            )
            .bind(mapped_status)
            .bind(err_msg)
            .bind(job_id)
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await?;
    Ok(true)
}

/// Validates Meta webhook signature and processes status events idempotently.
pub async fn process_webhook_event(
    pool: &PgPool,
    config: &AppConfig,
    raw_body: &[u8],
    signature_header: Option<&str>,
) -> AppResult<WebhookProcessSummary> {
    if !verify_webhook_signature(raw_body, signature_header, &config.whatsapp_app_secret) {
        return Err(AppError::unauthorized("Signature webhook tidak valid"));
    }

    let payload: Value = serde_json::from_slice(raw_body)
        .map_err(|_| AppError::bad_request("Payload webhook bukan JSON valid"))?;

    let mut processed = 0usize;
    let mut duplicates = 0usize;

    let entries = payload
        .get("entry")
        .and_then(|e| e.as_array())
        .cloned()
        .unwrap_or_default();

    for entry in entries {
        let changes = entry
            .get("changes")
            .and_then(|c| c.as_array())
            .cloned()
            .unwrap_or_default();

        for change in changes {
            let statuses = change
                .get("value")
                .and_then(|v| v.get("statuses"))
                .and_then(|s| s.as_array())
                .cloned()
                .unwrap_or_default();

            for st in statuses {
                let Some(provider_msg_id) = st.get("id").and_then(|v| v.as_str()) else {
                    continue;
                };
                let Some(raw_status) = st.get("status").and_then(|v| v.as_str()) else {
                    continue;
                };
                let timestamp = st
                    .get("timestamp")
                    .and_then(|v| {
                        v.as_str()
                            .map(str::to_string)
                            .or_else(|| v.as_i64().map(|n| n.to_string()))
                    })
                    .unwrap_or_default();

                let mapped_status = match raw_status.to_lowercase().as_str() {
                    "sent" => "AUTO_SENT",
                    "delivered" => "DELIVERED",
                    "read" => "READ",
                    "failed" => "FAILED",
                    _ => continue,
                };

                let dedup_key = sha256_hex(&format!(
                    "{}:{}:{}",
                    provider_msg_id, mapped_status, timestamp
                ));

                let err_msg: Option<String> = st
                    .get("errors")
                    .and_then(|e| e.as_array())
                    .and_then(|arr| arr.first())
                    .and_then(|item| item.get("title").or_else(|| item.get("message")))
                    .and_then(|m| m.as_str())
                    .map(str::to_string);

                if apply_message_status_event(
                    pool,
                    &dedup_key,
                    provider_msg_id,
                    mapped_status,
                    err_msg.as_deref(),
                    &st,
                )
                .await?
                {
                    processed += 1;
                } else {
                    duplicates += 1;
                }
            }
        }
    }

    Ok(WebhookProcessSummary {
        processed,
        duplicates,
    })
}

/// Processes Fonnte message status webhooks (`{ device, id, stateid, status, state }`).
pub async fn process_fonnte_webhook_event(
    pool: &PgPool,
    config: &AppConfig,
    raw_body: &[u8],
    provided_token: Option<&str>,
) -> AppResult<WebhookProcessSummary> {
    let expected = config.fonnte_webhook_token.trim();
    let matches_token = provided_token
        .map(str::trim)
        .map(|t| !expected.is_empty() && t == expected)
        .unwrap_or(false);
    if !matches_token {
        return Err(AppError::unauthorized("Token webhook Fonnte tidak valid"));
    }

    let payload: Value = serde_json::from_slice(raw_body)
        .map_err(|_| AppError::bad_request("Payload webhook Fonnte bukan JSON valid"))?;

    let id_val = payload.get("id").and_then(|v| {
        v.as_str()
            .map(str::to_string)
            .or_else(|| v.as_i64().map(|n| n.to_string()))
    });
    let Some(provider_msg_id) = id_val.filter(|s| !s.trim().is_empty()) else {
        return Ok(WebhookProcessSummary {
            processed: 0,
            duplicates: 0,
        });
    };

    let raw_status = payload
        .get("status")
        .or_else(|| payload.get("state"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let mapped_status = match raw_status.trim().to_lowercase().as_str() {
        "processing" | "sent" => "AUTO_SENT",
        "delivered" => "DELIVERED",
        "read" => "READ",
        "failed" => "FAILED",
        _ => {
            return Ok(WebhookProcessSummary {
                processed: 0,
                duplicates: 0,
            });
        }
    };

    let stateid = payload
        .get("stateid")
        .and_then(|v| {
            v.as_str()
                .map(str::to_string)
                .or_else(|| v.as_i64().map(|n| n.to_string()))
        })
        .unwrap_or_default();

    let dedup_key = sha256_hex(&format!(
        "fonnte:{}:{}:{}",
        provider_msg_id, mapped_status, stateid
    ));
    let err_msg = if mapped_status == "FAILED" {
        payload
            .get("reason")
            .and_then(|v| v.as_str())
            .map(str::to_string)
    } else {
        None
    };

    let is_new = apply_message_status_event(
        pool,
        &dedup_key,
        &provider_msg_id,
        mapped_status,
        err_msg.as_deref(),
        &payload,
    )
    .await?;

    Ok(WebhookProcessSummary {
        processed: usize::from(is_new),
        duplicates: usize::from(!is_new),
    })
}
