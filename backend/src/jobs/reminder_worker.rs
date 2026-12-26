use chrono::{Duration, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    config::AppConfig,
    infrastructure::{
        phone::{format_rupiah, is_valid_e164},
        security::decrypt_secret,
    },
    modules::{
        debts::service::{
            build_debt_reminder_message, load_unpaid_debt_reminder_context_conn,
            DebtReminderContext,
        },
        whatsapp::{
            provider::{ProviderSendRequest, WhatsAppProvider},
            service::delivery_method_for_provider,
        },
    },
};

/// Exponential backoff delays in minutes per PRD Section 11.12.
pub fn retry_delay_minutes(attempt_number: i32) -> i64 {
    match attempt_number {
        1 => 1,
        2 => 5,
        3 => 15,
        _ => 60,
    }
}

#[derive(Debug, FromRow)]
struct ClaimedReminder {
    id: Uuid,
    user_id: Uuid,
    customer_id: Uuid,
    attempt_count: i32,
    max_attempts: i32,
}

#[derive(Debug, FromRow)]
struct ReminderEligibilityData {
    customer_name: String,
    whatsapp_phone: Option<String>,
    whatsapp_opt_in: bool,
    whatsapp_opt_out_at: Option<chrono::DateTime<Utc>>,
    customer_is_active: bool,
    shop_name: String,
    shop_timezone: String,
    reminder_enabled: bool,
    delivery_mode: String,
    fallback_enabled: bool,
    reminder_template: Option<String>,
    wa_provider: String,
    wa_enabled: bool,
    wa_phone_number_id: Option<String>,
    wa_encrypted_token: Option<String>,
}

#[derive(Debug, Default)]
pub struct WorkerCycleStats {
    pub recovered: usize,
    pub sent: usize,
    pub cancelled: usize,
    pub skipped: usize,
    pub retried: usize,
    pub failed: usize,
}

/// Recovers reminders stuck in `AUTO_PROCESSING` after worker crash/restart (Section 16.4).
pub async fn recover_stuck_jobs(
    pool: &PgPool,
    stuck_timeout_secs: i64,
) -> Result<usize, sqlx::Error> {
    let cutoff = Utc::now() - Duration::seconds(stuck_timeout_secs.max(1));
    let mut tx = pool.begin().await?;

    let stuck_ids: Vec<(Uuid, i32, i32)> = sqlx::query_as(
        "SELECT id, attempt_count, max_attempts
         FROM reminder_jobs
         WHERE status = 'AUTO_PROCESSING'
           AND auto_claimed_at IS NOT NULL
           AND auto_claimed_at <= $1
         ORDER BY auto_claimed_at ASC
         FOR UPDATE SKIP LOCKED
         LIMIT 20",
    )
    .bind(cutoff)
    .fetch_all(&mut *tx)
    .await?;

    let mut recovered = 0usize;
    for (job_id, attempt_count, max_attempts) in stuck_ids {
        // Check whether a prior attempt already received a provider_message_id (avoid duplicate send!).
        let prev_msg_id: Option<String> = sqlx::query_scalar(
            "SELECT provider_message_id FROM reminder_job_attempts
             WHERE reminder_job_id = $1 AND provider_message_id IS NOT NULL
             ORDER BY attempted_at DESC LIMIT 1",
        )
        .bind(job_id)
        .fetch_optional(&mut *tx)
        .await?
        .flatten();

        if let Some(mid) = prev_msg_id {
            sqlx::query(
                "UPDATE reminder_jobs
                 SET status = 'AUTO_SENT',
                     provider_message_id = $1,
                     auto_sent_at = COALESCE(auto_sent_at, NOW()),
                     error_message = 'Dipulihkan dari status AUTO_PROCESSING setelah restart worker',
                     updated_at = NOW()
                 WHERE id = $2",
            )
            .bind(mid)
            .bind(job_id)
            .execute(&mut *tx)
            .await?;
        } else if attempt_count >= max_attempts {
            sqlx::query(
                "UPDATE reminder_jobs
                 SET status = 'FAILED',
                     error_message = 'Job terhenti melebihi batas percobaan',
                     updated_at = NOW()
                 WHERE id = $1",
            )
            .bind(job_id)
            .execute(&mut *tx)
            .await?;
        } else {
            sqlx::query(
                "UPDATE reminder_jobs
                 SET status = 'PENDING',
                     auto_claimed_at = NULL,
                     next_retry_at = NOW(),
                     error_message = 'Dipulihkan untuk percobaan ulang setelah worker terhenti',
                     updated_at = NOW()
                 WHERE id = $1",
            )
            .bind(job_id)
            .execute(&mut *tx)
            .await?;
        }
        recovered += 1;
    }

    tx.commit().await?;
    Ok(recovered)
}

/// Claims and processes due reminders safely across concurrent workers (`FOR UPDATE SKIP LOCKED`).
pub async fn process_due_reminders(
    pool: &PgPool,
    config: &AppConfig,
    provider: &dyn WhatsAppProvider,
    batch_size: i64,
) -> Result<WorkerCycleStats, sqlx::Error> {
    let mut stats = WorkerCycleStats::default();

    for _ in 0..batch_size.max(1) {
        let claim = claim_next_due_reminder(pool, config).await?;
        let Some(job_ctx) = claim else {
            break;
        };

        match job_ctx {
            ClaimOutcome::Cancelled => stats.cancelled += 1,
            ClaimOutcome::Skipped => stats.skipped += 1,
            ClaimOutcome::Failed => stats.failed += 1,
            ClaimOutcome::Ready(ready) => {
                let ReadyReminder {
                    job,
                    provider_type,
                    phone_number_id,
                    access_token,
                    recipient_phone,
                    customer_name,
                    shop_name,
                    template_name,
                    debt_ctx,
                } = *ready;
                let delivery_method = delivery_method_for_provider(&provider_type);
                let message = build_debt_reminder_message(&debt_ctx);
                let attempt_number = job.attempt_count + 1;

                let send_res = provider
                    .send_message(ProviderSendRequest {
                        provider_type,
                        phone_number_id,
                        access_token,
                        recipient_phone: recipient_phone.clone(),
                        template_name: template_name.clone(),
                        template_params: vec![
                            customer_name,
                            shop_name,
                            format_rupiah(debt_ctx.total_debt),
                            format_rupiah(debt_ctx.total_paid),
                            format_rupiah(debt_ctx.remaining_debt),
                        ],
                        text_body: message.clone(),
                    })
                    .await;

                match send_res {
                    Ok(ok) => {
                        let mut tx = pool.begin().await?;
                        sqlx::query(
                            "INSERT INTO reminder_job_attempts (
                                id, reminder_job_id, attempt_number, http_status,
                                provider_message_id, is_permanent_failure
                             ) VALUES ($1, $2, $3, $4, $5, FALSE)",
                        )
                        .bind(Uuid::new_v4())
                        .bind(job.id)
                        .bind(attempt_number)
                        .bind(ok.http_status as i32)
                        .bind(&ok.message_id)
                        .execute(&mut *tx)
                        .await?;

                        sqlx::query(
                            "UPDATE reminder_jobs
                             SET status = 'AUTO_SENT',
                                 auto_sent_at = NOW(),
                                 provider_message_id = $1,
                                 attempt_count = $2,
                                 next_retry_at = NULL,
                                 error_message = NULL,
                                 updated_at = NOW()
                             WHERE id = $3",
                        )
                        .bind(&ok.message_id)
                        .bind(attempt_number)
                        .bind(job.id)
                        .execute(&mut *tx)
                        .await?;

                        sqlx::query(
                            "INSERT INTO whatsapp_message_logs (
                                id, user_id, customer_id, reminder_job_id, recipient_phone,
                                message_type, delivery_method, template_name, message_content,
                                status, provider_message_id
                             ) VALUES ($1, $2, $3, $4, $5, 'DEBT_REMINDER', $6, $7, $8, 'AUTO_SENT', $9)",
                        )
                        .bind(Uuid::new_v4())
                        .bind(job.user_id)
                        .bind(job.customer_id)
                        .bind(job.id)
                        .bind(&recipient_phone)
                        .bind(delivery_method)
                        .bind(&template_name)
                        .bind(&message)
                        .bind(&ok.message_id)
                        .execute(&mut *tx)
                        .await?;
                        tx.commit().await?;
                        stats.sent += 1;
                    }
                    Err(err) => {
                        let mut tx = pool.begin().await?;
                        sqlx::query(
                            "INSERT INTO reminder_job_attempts (
                                id, reminder_job_id, attempt_number, http_status,
                                provider_error_code, error_message, is_permanent_failure
                             ) VALUES ($1, $2, $3, $4, $5, $6, $7)",
                        )
                        .bind(Uuid::new_v4())
                        .bind(job.id)
                        .bind(attempt_number)
                        .bind(err.http_status.map(|s| s as i32))
                        .bind(&err.error_code)
                        .bind(&err.message)
                        .bind(err.is_permanent)
                        .execute(&mut *tx)
                        .await?;

                        if err.is_permanent || attempt_number >= job.max_attempts {
                            sqlx::query(
                                "UPDATE reminder_jobs
                                 SET status = 'FAILED',
                                     attempt_count = $1,
                                     next_retry_at = NULL,
                                     error_message = $2,
                                     updated_at = NOW()
                                 WHERE id = $3",
                            )
                            .bind(attempt_number)
                            .bind(&err.message)
                            .bind(job.id)
                            .execute(&mut *tx)
                            .await?;

                            sqlx::query(
                                "INSERT INTO whatsapp_message_logs (
                                    id, user_id, customer_id, reminder_job_id, recipient_phone,
                                    message_type, delivery_method, template_name, message_content,
                                    status, error_message
                                 ) VALUES ($1, $2, $3, $4, $5, 'DEBT_REMINDER', $6, $7, $8, 'FAILED', $9)",
                            )
                            .bind(Uuid::new_v4())
                            .bind(job.user_id)
                            .bind(job.customer_id)
                            .bind(job.id)
                            .bind(&recipient_phone)
                            .bind(delivery_method)
                            .bind(&template_name)
                            .bind(&message)
                            .bind(&err.message)
                            .execute(&mut *tx)
                            .await?;
                            stats.failed += 1;
                        } else {
                            let delay = retry_delay_minutes(attempt_number);
                            let next_retry = Utc::now() + Duration::minutes(delay);
                            sqlx::query(
                                "UPDATE reminder_jobs
                                 SET status = 'PENDING',
                                     auto_claimed_at = NULL,
                                     attempt_count = $1,
                                     next_retry_at = $2,
                                     error_message = $3,
                                     updated_at = NOW()
                                 WHERE id = $4",
                            )
                            .bind(attempt_number)
                            .bind(next_retry)
                            .bind(&err.message)
                            .bind(job.id)
                            .execute(&mut *tx)
                            .await?;
                            stats.retried += 1;
                        }
                        tx.commit().await?;
                    }
                }
            }
        }
    }

    Ok(stats)
}

struct ReadyReminder {
    job: ClaimedReminder,
    provider_type: String,
    phone_number_id: String,
    access_token: String,
    recipient_phone: String,
    customer_name: String,
    shop_name: String,
    template_name: Option<String>,
    debt_ctx: DebtReminderContext,
}

enum ClaimOutcome {
    Cancelled,
    Skipped,
    Failed,
    Ready(Box<ReadyReminder>),
}

/// Validates ALL 12 eligibility rules (PRD Section 11.7) inside a locked DB transaction
/// before transitioning to `AUTO_PROCESSING` and before calling the external provider.
async fn claim_next_due_reminder(
    pool: &PgPool,
    config: &AppConfig,
) -> Result<Option<ClaimOutcome>, sqlx::Error> {
    let mut tx = pool.begin().await?;

    let candidate = sqlx::query_as::<_, ClaimedReminder>(
        "SELECT id, user_id, customer_id, attempt_count, max_attempts
         FROM reminder_jobs
         WHERE status IN ('PENDING', 'MANUAL_OPENED')
           AND delivery_mode IN ('AUTOMATIC_ONLY', 'MANUAL_WITH_AUTO_FALLBACK')
           AND scheduled_at IS NOT NULL
           AND scheduled_at <= NOW()
           AND (next_retry_at IS NULL OR next_retry_at <= NOW())
         ORDER BY scheduled_at ASC
         FOR UPDATE SKIP LOCKED
         LIMIT 1",
    )
    .fetch_optional(&mut *tx)
    .await?;

    let Some(job) = candidate else {
        tx.commit().await?;
        return Ok(None);
    };

    // Check duplicate AUTO_PROCESSING for the same customer.
    let dup: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM reminder_jobs
         WHERE user_id = $1 AND customer_id = $2
           AND status = 'AUTO_PROCESSING' AND id <> $3
         LIMIT 1",
    )
    .bind(job.user_id)
    .bind(job.customer_id)
    .bind(job.id)
    .fetch_optional(&mut *tx)
    .await?;

    if dup.is_some() {
        tx.commit().await?;
        return Ok(Some(ClaimOutcome::Skipped));
    }

    // Load fresh customer, shop, reminder settings, and WhatsApp settings.
    let data = sqlx::query_as::<_, ReminderEligibilityData>(
        "SELECT c.name AS customer_name,
                c.whatsapp_phone,
                c.whatsapp_opt_in,
                c.whatsapp_opt_out_at,
                c.is_active AS customer_is_active,
                COALESCE(s.name, 'WarungPOS') AS shop_name,
                COALESCE(s.timezone, 'Asia/Jakarta') AS shop_timezone,
                COALESCE(rs.is_enabled, FALSE) AS reminder_enabled,
                COALESCE(rs.delivery_mode, 'MANUAL_ONLY') AS delivery_mode,
                COALESCE(rs.fallback_enabled, FALSE) AS fallback_enabled,
                rs.reminder_template,
                COALESCE(ws.provider, 'FONNTE') AS wa_provider,
                COALESCE(ws.is_enabled, FALSE) AS wa_enabled,
                ws.phone_number_id AS wa_phone_number_id,
                ws.encrypted_access_token AS wa_encrypted_token
         FROM customers c
         LEFT JOIN shops s ON s.user_id = c.user_id
         LEFT JOIN reminder_settings rs ON rs.user_id = c.user_id
         LEFT JOIN whatsapp_settings ws ON ws.user_id = c.user_id
         WHERE c.id = $1 AND c.user_id = $2",
    )
    .bind(job.customer_id)
    .bind(job.user_id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some(info) = data else {
        sqlx::query(
            "UPDATE reminder_jobs SET status = 'CANCELLED', error_message = 'Pelanggan tidak ditemukan', updated_at = NOW() WHERE id = $1",
        )
        .bind(job.id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(Some(ClaimOutcome::Cancelled));
    };

    // Re-check owner settings (Rule 9: fallback/auto must still be enabled!).
    let auto_allowed = info.reminder_enabled
        && (info.delivery_mode == "AUTOMATIC_ONLY"
            || (info.delivery_mode == "MANUAL_WITH_AUTO_FALLBACK" && info.fallback_enabled));

    if !auto_allowed {
        // Do not send automatically; push scheduled_at out or leave cancelled if disabled.
        sqlx::query(
            "UPDATE reminder_jobs
             SET status = 'CANCELLED',
                 error_message = 'Pengiriman otomatis/fallback dinonaktifkan oleh pemilik',
                 updated_at = NOW()
             WHERE id = $1",
        )
        .bind(job.id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(Some(ClaimOutcome::Cancelled));
    }

    // Re-check latest aggregate unpaid/partial debt balance & items (Rule 4 & Section 11.10).
    let tz = info
        .shop_timezone
        .parse::<chrono_tz::Tz>()
        .unwrap_or(chrono_tz::Asia::Jakarta);
    let debt_ctx =
        load_unpaid_debt_reminder_context_conn(&mut tx, job.user_id, job.customer_id, tz).await?;

    if debt_ctx.remaining_debt <= 0 {
        sqlx::query(
            "UPDATE reminder_jobs
             SET status = 'CANCELLED',
                 error_message = 'Utang telah lunas sebelum pengiriman otomatis',
                 updated_at = NOW()
             WHERE id = $1",
        )
        .bind(job.id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(Some(ClaimOutcome::Cancelled));
    }

    // Rule 5: active customer.
    if !info.customer_is_active {
        sqlx::query(
            "UPDATE reminder_jobs SET status = 'CANCELLED', error_message = 'Pelanggan tidak aktif', updated_at = NOW() WHERE id = $1",
        )
        .bind(job.id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(Some(ClaimOutcome::Cancelled));
    }

    // Rule 7 & 8: opt-in required and no opt-out.
    if !info.whatsapp_opt_in || info.whatsapp_opt_out_at.is_some() {
        sqlx::query(
            "UPDATE reminder_jobs
             SET status = 'CANCELLED',
                 error_message = 'Pelanggan belum opt-in atau telah opt-out WhatsApp',
                 updated_at = NOW()
             WHERE id = $1",
        )
        .bind(job.id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(Some(ClaimOutcome::Cancelled));
    }

    // Rule 6: valid E.164 WhatsApp phone (permanent failure, do NOT retry!).
    let Some(wa_phone) = info.whatsapp_phone.filter(|p| is_valid_e164(p)) else {
        sqlx::query(
            "UPDATE reminder_jobs
             SET status = 'FAILED',
                 error_message = 'Nomor WhatsApp pelanggan tidak valid atau belum tersedia',
                 updated_at = NOW()
             WHERE id = $1",
        )
        .bind(job.id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(Some(ClaimOutcome::Failed));
    };

    // Rule 10: WhatsApp gateway (Fonnte or Meta Cloud API) configured.
    let is_fonnte = info.wa_provider.eq_ignore_ascii_case("FONNTE");
    let Some(enc_token) = info.wa_encrypted_token.filter(|s| !s.is_empty()) else {
        sqlx::query(
            "UPDATE reminder_jobs
             SET status = 'FAILED',
                 error_message = 'WhatsApp Gateway belum dikonfigurasi',
                 updated_at = NOW()
             WHERE id = $1",
        )
        .bind(job.id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(Some(ClaimOutcome::Failed));
    };

    let phone_number_id = if is_fonnte {
        info.wa_phone_number_id.unwrap_or_default()
    } else {
        match info.wa_phone_number_id.filter(|s| !s.is_empty()) {
            Some(pid) => pid,
            None => {
                sqlx::query(
                    "UPDATE reminder_jobs
                     SET status = 'FAILED',
                         error_message = 'Phone Number ID WhatsApp Cloud API belum dikonfigurasi',
                         updated_at = NOW()
                     WHERE id = $1",
                )
                .bind(job.id)
                .execute(&mut *tx)
                .await?;
                tx.commit().await?;
                return Ok(Some(ClaimOutcome::Failed));
            }
        }
    };

    if !info.wa_enabled {
        sqlx::query(
            "UPDATE reminder_jobs
             SET status = 'CANCELLED',
                 error_message = 'WhatsApp Cloud API dinonaktifkan',
                 updated_at = NOW()
             WHERE id = $1",
        )
        .bind(job.id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(Some(ClaimOutcome::Cancelled));
    }

    let Ok(access_token) = decrypt_secret(&enc_token, &config.token_encryption_key) else {
        sqlx::query(
            "UPDATE reminder_jobs
             SET status = 'FAILED',
                 error_message = 'Gagal mendekripsi kredensial WhatsApp',
                 updated_at = NOW()
             WHERE id = $1",
        )
        .bind(job.id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(Some(ClaimOutcome::Failed));
    };

    // Atomically transition to AUTO_PROCESSING before releasing DB lock & calling Meta API.
    sqlx::query(
        "UPDATE reminder_jobs
         SET status = 'AUTO_PROCESSING',
             auto_claimed_at = NOW(),
             updated_at = NOW()
         WHERE id = $1",
    )
    .bind(job.id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Some(ClaimOutcome::Ready(Box::new(ReadyReminder {
        job,
        provider_type: info.wa_provider,
        phone_number_id,
        access_token,
        recipient_phone: wa_phone,
        customer_name: info.customer_name,
        shop_name: info.shop_name,
        template_name: info.reminder_template,
        debt_ctx,
    }))))
}
