use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use serde_json::json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    infrastructure::{
        error::{AppError, AppResult},
        phone::build_click_to_chat_url,
        response::{normalize_pagination, PaginationMeta},
    },
    modules::{
        auth::repository::write_audit_log,
        debts::service::{
            build_debt_reminder_message, load_unpaid_debt_reminder_context,
            load_unpaid_debt_reminder_context_conn,
        },
        reminders::dto::{
            ListRemindersQuery, ManualOpenResponseDto, ReminderAttemptDto, ReminderDetailDto,
            ReminderJobDto, ReminderSettingsDto, UpdateReminderSettingsRequest,
        },
        transactions::service::{enqueue_or_attach_debt_reminder, get_shop_timezone},
        whatsapp::service::is_cloud_api_configured,
    },
};

#[derive(Debug, FromRow)]
struct ReminderSettingRow {
    is_enabled: bool,
    delivery_mode: String,
    fallback_enabled: bool,
    fallback_delay_minutes: i32,
    reminder_template: Option<String>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct ReminderQueryRow {
    id: Uuid,
    customer_id: Uuid,
    customer_name: String,
    customer_whatsapp_phone: Option<String>,
    customer_opt_in: bool,
    reminder_type: String,
    delivery_mode: String,
    status: String,
    scheduled_at: Option<DateTime<Utc>>,
    manual_opened_at: Option<DateTime<Utc>>,
    manual_confirmed_at: Option<DateTime<Utc>>,
    auto_claimed_at: Option<DateTime<Utc>>,
    auto_sent_at: Option<DateTime<Utc>>,
    provider_message_id: Option<String>,
    attempt_count: i32,
    max_attempts: i32,
    next_retry_at: Option<DateTime<Utc>>,
    error_message: Option<String>,
    total_debt: i64,
    total_paid: i64,
    remaining_debt: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

async fn build_reminder_dto(
    pool: &PgPool,
    user_id: Uuid,
    tz: Tz,
    r: ReminderQueryRow,
) -> AppResult<ReminderJobDto> {
    let ctx = load_unpaid_debt_reminder_context(pool, user_id, r.customer_id, tz).await?;
    let reminder_message = build_debt_reminder_message(&ctx);
    let click_to_chat_url = r
        .customer_whatsapp_phone
        .as_deref()
        .filter(|_| ctx.remaining_debt > 0)
        .and_then(|p| build_click_to_chat_url(p, &reminder_message).ok());

    Ok(ReminderJobDto {
        id: r.id,
        customer_id: r.customer_id,
        customer_name: r.customer_name,
        customer_whatsapp_phone: r.customer_whatsapp_phone,
        customer_opt_in: r.customer_opt_in,
        reminder_type: r.reminder_type,
        delivery_mode: r.delivery_mode,
        status: r.status,
        scheduled_at: r.scheduled_at,
        manual_opened_at: r.manual_opened_at,
        manual_confirmed_at: r.manual_confirmed_at,
        auto_claimed_at: r.auto_claimed_at,
        auto_sent_at: r.auto_sent_at,
        provider_message_id: r.provider_message_id,
        attempt_count: r.attempt_count,
        max_attempts: r.max_attempts,
        next_retry_at: r.next_retry_at,
        error_message: r.error_message,
        total_debt: r.total_debt,
        total_paid: r.total_paid,
        remaining_debt: r.remaining_debt,
        reminder_message,
        click_to_chat_url,
        created_at: r.created_at,
        updated_at: r.updated_at,
    })
}

pub fn validate_delivery_mode(mode: &str) -> AppResult<&'static str> {
    match mode.trim().to_uppercase().as_str() {
        "MANUAL_ONLY" => Ok("MANUAL_ONLY"),
        "AUTOMATIC_ONLY" => Ok("AUTOMATIC_ONLY"),
        "MANUAL_WITH_AUTO_FALLBACK" => Ok("MANUAL_WITH_AUTO_FALLBACK"),
        _ => Err(AppError::unprocessable(
            "INVALID_DELIVERY_MODE",
            "Mode reminder tidak valid (MANUAL_ONLY, AUTOMATIC_ONLY, MANUAL_WITH_AUTO_FALLBACK)",
        )),
    }
}

pub async fn get_settings(pool: &PgPool, user_id: Uuid) -> AppResult<ReminderSettingsDto> {
    let whatsapp_configured = is_cloud_api_configured(pool, user_id).await?;
    let row = sqlx::query_as::<_, ReminderSettingRow>(
        "SELECT is_enabled, delivery_mode, fallback_enabled, fallback_delay_minutes,
                reminder_template, updated_at
         FROM reminder_settings WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    if let Some(r) = row {
        Ok(ReminderSettingsDto {
            is_enabled: r.is_enabled,
            delivery_mode: r.delivery_mode,
            fallback_enabled: r.fallback_enabled,
            fallback_delay_minutes: r.fallback_delay_minutes,
            reminder_template: r.reminder_template,
            whatsapp_configured,
            updated_at: r.updated_at,
        })
    } else {
        Ok(ReminderSettingsDto {
            is_enabled: false,
            delivery_mode: "MANUAL_ONLY".to_string(),
            fallback_enabled: false,
            fallback_delay_minutes: 60,
            reminder_template: None,
            whatsapp_configured,
            updated_at: Utc::now(),
        })
    }
}

pub async fn update_settings(
    pool: &PgPool,
    user_id: Uuid,
    req: UpdateReminderSettingsRequest,
) -> AppResult<ReminderSettingsDto> {
    let mode = validate_delivery_mode(&req.delivery_mode)?;
    let wa_configured = is_cloud_api_configured(pool, user_id).await?;

    let wants_auto =
        mode == "AUTOMATIC_ONLY" || (mode == "MANUAL_WITH_AUTO_FALLBACK" && req.fallback_enabled);
    if req.is_enabled && wants_auto && !wa_configured {
        return Err(AppError::unprocessable(
            "WHATSAPP_NOT_CONFIGURED",
            "Aktifkan dan konfigurasikan WhatsApp Cloud API terlebih dahulu sebelum mengaktifkan pengiriman otomatis atau fallback",
        ));
    }

    let fallback_enabled = if mode == "MANUAL_ONLY" {
        false
    } else {
        req.fallback_enabled
    };
    let template = req
        .reminder_template
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO reminder_settings (
            id, user_id, is_enabled, delivery_mode, fallback_enabled,
            fallback_delay_minutes, reminder_template, updated_at
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, NOW())
         ON CONFLICT (user_id) DO UPDATE SET
            is_enabled = EXCLUDED.is_enabled,
            delivery_mode = EXCLUDED.delivery_mode,
            fallback_enabled = EXCLUDED.fallback_enabled,
            fallback_delay_minutes = EXCLUDED.fallback_delay_minutes,
            reminder_template = EXCLUDED.reminder_template,
            updated_at = NOW()",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(req.is_enabled)
    .bind(mode)
    .bind(fallback_enabled)
    .bind(req.fallback_delay_minutes)
    .bind(&template)
    .execute(&mut *tx)
    .await?;

    if req.is_enabled {
        let delay_mins = req.fallback_delay_minutes.max(1);
        if mode == "AUTOMATIC_ONLY" {
            sqlx::query(
                "UPDATE reminder_jobs
                 SET delivery_mode = $1,
                     scheduled_at = LEAST(COALESCE(scheduled_at, NOW()), NOW()),
                     updated_at = NOW()
                 WHERE user_id = $2
                   AND status IN ('PENDING', 'MANUAL_OPENED')",
            )
            .bind(mode)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
        } else {
            sqlx::query(
                "UPDATE reminder_jobs
                 SET delivery_mode = $1,
                     scheduled_at = NOW() + make_interval(mins => $2),
                     updated_at = NOW()
                 WHERE user_id = $3
                   AND status IN ('PENDING', 'MANUAL_OPENED')",
            )
            .bind(mode)
            .bind(delay_mins)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
        }

        let unreminded_txs: Vec<(Uuid, Uuid)> = sqlx::query_as(
            "SELECT t.id, t.customer_id
             FROM transactions t
             WHERE t.user_id = $1
               AND t.transaction_status = 'ACTIVE'
               AND t.transaction_type = 'CREDIT'
               AND t.customer_id IS NOT NULL
               AND (
                   t.total_amount - COALESCE((
                       SELECT SUM(tp.amount)::BIGINT
                       FROM transaction_payments tp
                       WHERE tp.transaction_id = t.id
                   ), 0)
               ) > 0
               AND NOT EXISTS (
                   SELECT 1 FROM reminder_job_transactions rjt
                   WHERE rjt.transaction_id = t.id
               )
             ORDER BY t.created_at ASC",
        )
        .bind(user_id)
        .fetch_all(&mut *tx)
        .await?;

        for (tx_id, customer_id) in unreminded_txs {
            enqueue_or_attach_debt_reminder(&mut tx, user_id, customer_id, tx_id).await?;
        }
    }

    write_audit_log(
        &mut *tx,
        user_id,
        "REMINDER_SETTINGS_UPDATED",
        "reminder_settings",
        None,
        json!({
            "is_enabled": req.is_enabled,
            "delivery_mode": mode,
            "fallback_enabled": fallback_enabled,
            "fallback_delay_minutes": req.fallback_delay_minutes,
        }),
    )
    .await?;
    tx.commit().await?;

    get_settings(pool, user_id).await
}

const REMINDER_SELECT_BASE: &str = r#"
    SELECT r.id, r.customer_id, c.name AS customer_name,
           c.whatsapp_phone AS customer_whatsapp_phone,
           (c.whatsapp_opt_in AND c.whatsapp_opt_out_at IS NULL) AS customer_opt_in,
           r.reminder_type, r.delivery_mode, r.status, r.scheduled_at,
           r.manual_opened_at, r.manual_confirmed_at, r.auto_claimed_at,
           r.auto_sent_at, r.provider_message_id, r.attempt_count, r.max_attempts,
           r.next_retry_at, r.error_message,
           COALESCE(debts.total_debt, 0)::BIGINT AS total_debt,
           COALESCE(debts.total_paid, 0)::BIGINT AS total_paid,
           COALESCE(debts.remaining_debt, 0)::BIGINT AS remaining_debt,
           r.created_at, r.updated_at
    FROM reminder_jobs r
    JOIN customers c ON c.id = r.customer_id AND c.user_id = r.user_id
    LEFT JOIN (
        SELECT t.customer_id,
               t.user_id,
               COALESCE(SUM(t.total_amount), 0)::BIGINT AS total_debt,
               COALESCE(SUM(COALESCE(tp.paid, 0)), 0)::BIGINT AS total_paid,
               COALESCE(SUM(GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)), 0)::BIGINT AS remaining_debt
        FROM transactions t
        LEFT JOIN LATERAL (
            SELECT COALESCE(SUM(tp.amount), 0)::BIGINT AS paid
            FROM transaction_payments tp
            WHERE tp.transaction_id = t.id AND tp.user_id = t.user_id
        ) tp ON TRUE
        WHERE t.transaction_status = 'ACTIVE'
          AND t.transaction_type = 'CREDIT'
        GROUP BY t.customer_id, t.user_id
    ) debts ON debts.customer_id = r.customer_id AND debts.user_id = r.user_id
"#;

pub async fn list_reminders(
    pool: &PgPool,
    user_id: Uuid,
    query: ListRemindersQuery,
    history_only: bool,
) -> AppResult<(Vec<ReminderJobDto>, PaginationMeta)> {
    let (page, per_page, offset) = normalize_pagination(query.page, query.per_page);

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM reminder_jobs r
         WHERE r.user_id = $1
           AND ($2::TEXT IS NULL OR r.status = UPPER($2))
           AND ($3::UUID IS NULL OR r.customer_id = $3)
           AND (
               ($4 = TRUE AND r.status IN ('MANUAL_SENT', 'AUTO_SENT', 'DELIVERED', 'READ', 'FAILED', 'CANCELLED'))
               OR ($4 = FALSE AND ($2::TEXT IS NOT NULL OR r.status IN ('PENDING', 'MANUAL_OPENED', 'AUTO_PROCESSING')))
           )",
    )
    .bind(user_id)
    .bind(&query.status)
    .bind(query.customer_id)
    .bind(history_only)
    .fetch_one(pool)
    .await?;

    let sql = format!(
        "{}
         WHERE r.user_id = $1
           AND ($2::TEXT IS NULL OR r.status = UPPER($2))
           AND ($3::UUID IS NULL OR r.customer_id = $3)
           AND (
               ($4 = TRUE AND r.status IN ('MANUAL_SENT', 'AUTO_SENT', 'DELIVERED', 'READ', 'FAILED', 'CANCELLED'))
               OR ($4 = FALSE AND ($2::TEXT IS NOT NULL OR r.status IN ('PENDING', 'MANUAL_OPENED', 'AUTO_PROCESSING')))
           )
         ORDER BY r.created_at DESC
         LIMIT $5 OFFSET $6",
        REMINDER_SELECT_BASE
    );

    let rows = sqlx::query_as::<_, ReminderQueryRow>(&sql)
        .bind(user_id)
        .bind(&query.status)
        .bind(query.customer_id)
        .bind(history_only)
        .bind(per_page)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let tz = get_shop_timezone(pool, user_id).await;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(build_reminder_dto(pool, user_id, tz, row).await?);
    }

    Ok((items, PaginationMeta::new(page, per_page, total.0)))
}

pub async fn get_reminder_detail(
    pool: &PgPool,
    user_id: Uuid,
    reminder_id: Uuid,
) -> AppResult<ReminderDetailDto> {
    let sql = format!(
        "{} WHERE r.id = $1 AND r.user_id = $2",
        REMINDER_SELECT_BASE
    );
    let row = sqlx::query_as::<_, ReminderQueryRow>(&sql)
        .bind(reminder_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::not_found("Reminder tidak ditemukan"))?;

    let transaction_ids: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT transaction_id FROM reminder_job_transactions WHERE reminder_job_id = $1",
    )
    .bind(reminder_id)
    .fetch_all(pool)
    .await?;

    let attempts = sqlx::query_as::<_, ReminderAttemptDto>(
        "SELECT id, attempt_number, http_status, provider_error_code, error_message,
                provider_message_id, is_permanent_failure, attempted_at
         FROM reminder_job_attempts
         WHERE reminder_job_id = $1
         ORDER BY attempt_number ASC",
    )
    .bind(reminder_id)
    .fetch_all(pool)
    .await?;

    let tz = get_shop_timezone(pool, user_id).await;
    let reminder = build_reminder_dto(pool, user_id, tz, row).await?;

    Ok(ReminderDetailDto {
        reminder,
        transaction_ids: transaction_ids.into_iter().map(|t| t.0).collect(),
        attempts,
    })
}

/// Marks a reminder as MANUAL_OPENED (does NOT mean sent!) and returns fresh Click-to-Chat URL.
pub async fn manual_open(
    pool: &PgPool,
    user_id: Uuid,
    reminder_id: Uuid,
) -> AppResult<ManualOpenResponseDto> {
    let mut tx = pool.begin().await?;

    let locked: Option<(Uuid, String, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT customer_id, status, manual_opened_at
         FROM reminder_jobs
         WHERE id = $1 AND user_id = $2
         FOR UPDATE",
    )
    .bind(reminder_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some((customer_id, status, _)) = locked else {
        return Err(AppError::not_found("Reminder tidak ditemukan"));
    };

    if matches!(
        status.as_str(),
        "AUTO_PROCESSING" | "AUTO_SENT" | "DELIVERED" | "READ" | "CANCELLED"
    ) {
        return Err(AppError::conflict(
            "REMINDER_LOCKED",
            "Reminder sedang/telah diproses otomatis atau sudah dibatalkan",
        ));
    }

    let customer: (Option<String>,) =
        sqlx::query_as("SELECT whatsapp_phone FROM customers WHERE id = $1 AND user_id = $2")
            .bind(customer_id)
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;

    let Some(wa_phone) = customer.0.filter(|s| !s.is_empty()) else {
        return Err(AppError::unprocessable(
            "MISSING_WHATSAPP_PHONE",
            "Nomor WhatsApp pelanggan belum tersedia",
        ));
    };

    let shop_tz_str: Option<String> =
        sqlx::query_scalar("SELECT timezone FROM shops WHERE user_id = $1")
            .bind(user_id)
            .fetch_optional(&mut *tx)
            .await?;
    let tz = shop_tz_str
        .and_then(|s| s.parse::<Tz>().ok())
        .unwrap_or(chrono_tz::Asia::Jakarta);

    let ctx = load_unpaid_debt_reminder_context_conn(&mut tx, user_id, customer_id, tz).await?;

    if ctx.remaining_debt <= 0 {
        sqlx::query(
            "UPDATE reminder_jobs SET status = 'CANCELLED', error_message = 'Utang sudah lunas', updated_at = NOW()
             WHERE id = $1",
        )
        .bind(reminder_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Err(AppError::conflict(
            "DEBT_ALREADY_PAID",
            "Utang pelanggan sudah lunas; reminder dibatalkan",
        ));
    }

    let opened_at: DateTime<Utc> = sqlx::query_scalar(
        "UPDATE reminder_jobs
         SET status = CASE WHEN status = 'MANUAL_SENT' THEN 'MANUAL_SENT' ELSE 'MANUAL_OPENED' END,
             manual_opened_at = COALESCE(manual_opened_at, NOW()),
             updated_at = NOW()
         WHERE id = $1 AND user_id = $2
         RETURNING manual_opened_at",
    )
    .bind(reminder_id)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    let message = build_debt_reminder_message(&ctx);
    let url = build_click_to_chat_url(&wa_phone, &message)?;

    Ok(ManualOpenResponseDto {
        reminder_id,
        status: "MANUAL_OPENED".to_string(),
        manual_opened_at: opened_at,
        click_to_chat_url: url,
        message,
        remaining_debt: ctx.remaining_debt,
    })
}

/// Owner confirms manual send. Rejects with 409 Conflict if worker already claimed/sent it!
pub async fn manual_confirm(
    pool: &PgPool,
    user_id: Uuid,
    reminder_id: Uuid,
) -> AppResult<ReminderJobDto> {
    let mut tx = pool.begin().await?;

    let locked: Option<(Uuid, String, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT customer_id, status, manual_opened_at
         FROM reminder_jobs
         WHERE id = $1 AND user_id = $2
         FOR UPDATE",
    )
    .bind(reminder_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some((customer_id, status, manual_opened_at)) = locked else {
        return Err(AppError::not_found("Reminder tidak ditemukan"));
    };

    if matches!(
        status.as_str(),
        "AUTO_PROCESSING" | "AUTO_SENT" | "DELIVERED" | "READ"
    ) {
        return Err(AppError::conflict(
            "ALREADY_AUTO_PROCESSED",
            "Reminder sedang atau telah diproses secara otomatis",
        ));
    }

    if status == "CANCELLED" {
        return Err(AppError::conflict(
            "REMINDER_CANCELLED",
            "Reminder telah dibatalkan",
        ));
    }

    if status == "MANUAL_SENT" {
        tx.commit().await?;
        return get_reminder_detail(pool, user_id, reminder_id)
            .await
            .map(|d| d.reminder);
    }

    if manual_opened_at.is_none() {
        return Err(AppError::bad_request(
            "Buka dan kirim pesan di WhatsApp terlebih dahulu sebelum konfirmasi pengiriman manual",
        ));
    }

    let customer: (Option<String>,) =
        sqlx::query_as("SELECT whatsapp_phone FROM customers WHERE id = $1 AND user_id = $2")
            .bind(customer_id)
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;

    let shop_tz_str: Option<String> =
        sqlx::query_scalar("SELECT timezone FROM shops WHERE user_id = $1")
            .bind(user_id)
            .fetch_optional(&mut *tx)
            .await?;
    let tz = shop_tz_str
        .and_then(|s| s.parse::<Tz>().ok())
        .unwrap_or(chrono_tz::Asia::Jakarta);

    let ctx = load_unpaid_debt_reminder_context_conn(&mut tx, user_id, customer_id, tz).await?;

    sqlx::query(
        "UPDATE reminder_jobs
         SET status = 'MANUAL_SENT',
             manual_confirmed_at = NOW(),
             updated_at = NOW()
         WHERE id = $1 AND user_id = $2",
    )
    .bind(reminder_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    let message = build_debt_reminder_message(&ctx);
    sqlx::query(
        "INSERT INTO whatsapp_message_logs (
            id, user_id, customer_id, reminder_job_id, recipient_phone,
            message_type, delivery_method, message_content, status
         ) VALUES ($1, $2, $3, $4, $5, 'DEBT_REMINDER', 'CLICK_TO_CHAT', $6, 'MANUAL_SENT')",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(customer_id)
    .bind(reminder_id)
    .bind(customer.0.unwrap_or_default())
    .bind(&message)
    .execute(&mut *tx)
    .await?;

    write_audit_log(
        &mut *tx,
        user_id,
        "REMINDER_MANUAL_CONFIRMED",
        "reminder_job",
        Some(reminder_id),
        json!({ "customer_id": customer_id }),
    )
    .await?;

    tx.commit().await?;
    get_reminder_detail(pool, user_id, reminder_id)
        .await
        .map(|d| d.reminder)
}

pub async fn cancel_reminder(
    pool: &PgPool,
    user_id: Uuid,
    reminder_id: Uuid,
) -> AppResult<ReminderJobDto> {
    let mut tx = pool.begin().await?;
    let locked: Option<(String,)> = sqlx::query_as(
        "SELECT status FROM reminder_jobs WHERE id = $1 AND user_id = $2 FOR UPDATE",
    )
    .bind(reminder_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some((status,)) = locked else {
        return Err(AppError::not_found("Reminder tidak ditemukan"));
    };

    if matches!(
        status.as_str(),
        "AUTO_PROCESSING" | "AUTO_SENT" | "DELIVERED" | "READ" | "MANUAL_SENT"
    ) {
        return Err(AppError::conflict(
            "CANNOT_CANCEL_REMINDER",
            "Reminder yang sedang diproses atau sudah terkirim tidak dapat dibatalkan",
        ));
    }

    sqlx::query(
        "UPDATE reminder_jobs
         SET status = 'CANCELLED',
             error_message = 'Dibatalkan oleh pemilik usaha',
             updated_at = NOW()
         WHERE id = $1 AND user_id = $2",
    )
    .bind(reminder_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    write_audit_log(
        &mut *tx,
        user_id,
        "REMINDER_CANCELLED",
        "reminder_job",
        Some(reminder_id),
        json!({}),
    )
    .await?;
    tx.commit().await?;

    get_reminder_detail(pool, user_id, reminder_id)
        .await
        .map(|d| d.reminder)
}
