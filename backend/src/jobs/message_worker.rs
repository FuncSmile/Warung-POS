use chrono::{Duration, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    config::AppConfig,
    infrastructure::{phone::is_valid_e164, security::decrypt_secret},
    jobs::reminder_worker::retry_delay_minutes,
    modules::whatsapp::{
        messages::{
            build_cash_transaction_message, build_credit_transaction_message,
            build_payment_confirmation_message,
        },
        provider::{ProviderSendRequest, WhatsAppProvider},
        service::{delivery_method_for_provider, get_settings_row},
    },
};

#[derive(Debug, FromRow)]
struct OutboxRow {
    id: Uuid,
    user_id: Uuid,
    event_type: String,
    aggregate_id: Uuid,
    payload: serde_json::Value,
    attempt_count: i32,
    max_attempts: i32,
}

#[derive(Debug, FromRow)]
struct CustomerRecipientRow {
    name: String,
    whatsapp_phone: Option<String>,
    whatsapp_opt_in: bool,
    whatsapp_opt_out_at: Option<chrono::DateTime<Utc>>,
    is_active: bool,
}

#[derive(Debug, Default)]
pub struct OutboxStats {
    pub processed: usize,
    pub retried: usize,
    pub failed: usize,
}

/// Processes transactional outbox events asynchronously for WhatsApp transaction receipts
/// and payment confirmations. Failures NEVER roll back committed financial records.
pub async fn process_outbox_events(
    pool: &PgPool,
    config: &AppConfig,
    provider: &dyn WhatsAppProvider,
    batch_size: i64,
) -> Result<OutboxStats, sqlx::Error> {
    let mut stats = OutboxStats::default();

    for _ in 0..batch_size.max(1) {
        let mut tx = pool.begin().await?;
        let event = sqlx::query_as::<_, OutboxRow>(
            "SELECT id, user_id, event_type, aggregate_id, payload, attempt_count, max_attempts
             FROM outbox_events
             WHERE status = 'PENDING'
               AND (next_retry_at IS NULL OR next_retry_at <= NOW())
             ORDER BY created_at ASC
             FOR UPDATE SKIP LOCKED
             LIMIT 1",
        )
        .fetch_optional(&mut *tx)
        .await?;

        let Some(evt) = event else {
            tx.commit().await?;
            break;
        };

        sqlx::query("UPDATE outbox_events SET status = 'PROCESSING' WHERE id = $1")
            .bind(evt.id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;

        let result = handle_single_event(pool, config, provider, &evt).await;
        match result {
            Ok(()) => {
                sqlx::query(
                    "UPDATE outbox_events
                     SET status = 'PROCESSED', processed_at = NOW(), error_message = NULL
                     WHERE id = $1",
                )
                .bind(evt.id)
                .execute(pool)
                .await?;
                stats.processed += 1;
            }
            Err((msg, is_permanent)) => {
                let next_attempt = evt.attempt_count + 1;
                if is_permanent || next_attempt >= evt.max_attempts {
                    sqlx::query(
                        "UPDATE outbox_events
                         SET status = 'FAILED', attempt_count = $1, error_message = $2
                         WHERE id = $3",
                    )
                    .bind(next_attempt)
                    .bind(&msg)
                    .bind(evt.id)
                    .execute(pool)
                    .await?;
                    stats.failed += 1;
                } else {
                    let delay = retry_delay_minutes(next_attempt);
                    sqlx::query(
                        "UPDATE outbox_events
                         SET status = 'PENDING',
                             attempt_count = $1,
                             next_retry_at = $2,
                             error_message = $3
                         WHERE id = $4",
                    )
                    .bind(next_attempt)
                    .bind(Utc::now() + Duration::minutes(delay))
                    .bind(&msg)
                    .bind(evt.id)
                    .execute(pool)
                    .await?;
                    stats.retried += 1;
                }
            }
        }
    }

    Ok(stats)
}

async fn handle_single_event(
    pool: &PgPool,
    config: &AppConfig,
    provider: &dyn WhatsAppProvider,
    evt: &OutboxRow,
) -> Result<(), (String, bool)> {
    if !matches!(
        evt.event_type.as_str(),
        "TRANSACTION_CREATED" | "PAYMENT_RECORDED"
    ) {
        // Audit/void events require no automatic outbound WA message in MVP.
        return Ok(());
    }

    let settings = get_settings_row(pool, evt.user_id)
        .await
        .map_err(|e| (e.to_string(), false))?;
    let Some(wa) = settings else {
        return Ok(());
    };
    if !wa.is_enabled {
        return Ok(());
    }
    if evt.event_type == "TRANSACTION_CREATED" && !wa.notify_on_transaction {
        return Ok(());
    }
    if evt.event_type == "PAYMENT_RECORDED" && !wa.notify_on_payment {
        return Ok(());
    }

    let is_fonnte = wa.provider.eq_ignore_ascii_case("FONNTE");
    let Some(enc_token) = wa.encrypted_access_token.filter(|s| !s.is_empty()) else {
        return Ok(());
    };
    let phone_number_id = if is_fonnte {
        wa.phone_number_id.unwrap_or_default()
    } else {
        match wa.phone_number_id.filter(|s| !s.is_empty()) {
            Some(pid) => pid,
            None => return Ok(()),
        }
    };
    let delivery_method = delivery_method_for_provider(&wa.provider);

    let customer_id_opt = evt
        .payload
        .get("customer_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok());
    let Some(customer_id) = customer_id_opt else {
        return Ok(());
    };

    let customer = sqlx::query_as::<_, CustomerRecipientRow>(
        "SELECT name, whatsapp_phone, whatsapp_opt_in, whatsapp_opt_out_at, is_active
         FROM customers WHERE id = $1 AND user_id = $2",
    )
    .bind(customer_id)
    .bind(evt.user_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| (e.to_string(), false))?;

    let Some(cust) = customer else {
        return Ok(());
    };
    if !cust.is_active || !cust.whatsapp_opt_in || cust.whatsapp_opt_out_at.is_some() {
        return Ok(());
    }
    let Some(recipient_phone) = cust.whatsapp_phone.filter(|p| is_valid_e164(p)) else {
        return Ok(());
    };
    let customer_name = cust.name;

    let shop_name: String = sqlx::query_scalar("SELECT name FROM shops WHERE user_id = $1")
        .bind(evt.user_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| "WarungPOS".to_string());

    let (tx_id, msg_type, message_body) = if evt.event_type == "TRANSACTION_CREATED" {
        let tx_id = evt.aggregate_id;
        let header: Option<(String, String, i64, String)> = sqlx::query_as(
            "SELECT transaction_number, transaction_type, total_amount, payment_status
             FROM transactions WHERE id = $1 AND user_id = $2",
        )
        .bind(tx_id)
        .bind(evt.user_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| (e.to_string(), false))?;
        let Some((tx_number, tx_type, total_amount, payment_status)) = header else {
            return Ok(());
        };
        let items: Vec<(String, i32, i64)> = sqlx::query_as(
            "SELECT product_name, quantity, subtotal FROM transaction_items WHERE transaction_id = $1",
        )
        .bind(tx_id)
        .fetch_all(pool)
        .await
        .map_err(|e| (e.to_string(), false))?;

        let initial_payment = evt
            .payload
            .get("initial_payment")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let remaining_debt = evt
            .payload
            .get("remaining_debt")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);

        let body = if tx_type == "CASH" {
            build_cash_transaction_message(
                Some(&customer_name),
                &shop_name,
                &tx_number,
                &items,
                total_amount,
                initial_payment,
            )
        } else {
            build_credit_transaction_message(
                &crate::modules::whatsapp::messages::CreditTransactionMessageParams {
                    customer_name: &customer_name,
                    shop_name: &shop_name,
                    transaction_number: &tx_number,
                    items: &items,
                    total_amount,
                    initial_payment,
                    remaining_debt,
                    payment_status: &payment_status,
                },
            )
        };
        (Some(tx_id), "TRANSACTION_NOTIFICATION", body)
    } else {
        let amount = evt
            .payload
            .get("amount")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);

        // Rincian transaksi yang dialokasikan pada pembayaran ini (bisa > 1 transaksi).
        let mut allocation_rows: Vec<(String, i64)> = Vec::new();
        let mut first_tx_id: Option<Uuid> = None;
        if let Some(arr) = evt.payload.get("allocations").and_then(|v| v.as_array()) {
            for item in arr {
                let tx_id = item
                    .get("transaction_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| Uuid::parse_str(s).ok());
                if first_tx_id.is_none() {
                    first_tx_id = tx_id;
                }
                let tx_number = match item.get("transaction_number").and_then(|v| v.as_str()) {
                    Some(n) => n.to_string(),
                    None => match tx_id {
                        Some(id) => sqlx::query_scalar::<_, String>(
                            "SELECT transaction_number FROM transactions WHERE id = $1 AND user_id = $2",
                        )
                        .bind(id)
                        .bind(evt.user_id)
                        .fetch_optional(pool)
                        .await
                        .ok()
                        .flatten()
                        .unwrap_or_default(),
                        None => String::new(),
                    },
                };
                let alloc_amount = item.get("amount").and_then(|v| v.as_i64()).unwrap_or(0);
                allocation_rows.push((tx_number, alloc_amount));
            }
        } else if let Some(tx_id) = evt
            .payload
            .get("transaction_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok())
        {
            first_tx_id = Some(tx_id);
            let tx_number: String = sqlx::query_scalar(
                "SELECT transaction_number FROM transactions WHERE id = $1 AND user_id = $2",
            )
            .bind(tx_id)
            .bind(evt.user_id)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten()
            .unwrap_or_default();
            allocation_rows.push((tx_number, amount));
        }

        // Utamakan snapshot total keseluruhan dari payload pembayaran.
        // Untuk event lama yang belum punya snapshot, hitung live dari DB.
        let snapshot = (
            evt.payload
                .get("customer_total_debt")
                .and_then(|v| v.as_i64()),
            evt.payload
                .get("customer_total_paid")
                .and_then(|v| v.as_i64()),
            evt.payload
                .get("customer_remaining_debt")
                .and_then(|v| v.as_i64()),
            evt.payload
                .get("customer_payment_status")
                .and_then(|v| v.as_str()),
        );
        let (total_debt, total_paid, remaining, status) = match snapshot {
            (Some(td), Some(tp), Some(rem), Some(st)) => (td, tp, rem, st.to_string()),
            _ => {
                let totals: (i64, i64, i64) = sqlx::query_as(
                    "SELECT COALESCE(SUM(t.total_amount), 0)::BIGINT,
                            COALESCE(SUM(COALESCE(tp.paid, 0)), 0)::BIGINT,
                            COALESCE(SUM(GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)), 0)::BIGINT
                     FROM transactions t
                     LEFT JOIN (
                         SELECT transaction_id, SUM(amount)::BIGINT AS paid
                         FROM transaction_payments
                         WHERE user_id = $1
                         GROUP BY transaction_id
                     ) tp ON tp.transaction_id = t.id
                     WHERE t.user_id = $1
                       AND t.customer_id = $2
                       AND t.transaction_status = 'ACTIVE'
                       AND t.transaction_type = 'CREDIT'",
                )
                .bind(evt.user_id)
                .bind(customer_id)
                .fetch_one(pool)
                .await
                .map_err(|e| (e.to_string(), false))?;
                let st = if totals.2 <= 0 {
                    "PAID"
                } else if totals.1 > 0 {
                    "PARTIAL"
                } else {
                    "UNPAID"
                };
                (totals.0, totals.1, totals.2, st.to_string())
            }
        };

        let body = build_payment_confirmation_message(
            &customer_name,
            &shop_name,
            amount,
            total_debt,
            total_paid,
            remaining,
            &status,
            &allocation_rows,
        );
        (first_tx_id, "PAYMENT_CONFIRMATION", body)
    };

    let access_token = decrypt_secret(&enc_token, &config.token_encryption_key)
        .map_err(|e| (e.to_string(), true))?;

    match provider
        .send_message(ProviderSendRequest {
            provider_type: wa.provider.clone(),
            phone_number_id,
            access_token,
            recipient_phone: recipient_phone.clone(),
            template_name: None,
            template_params: vec![],
            text_body: message_body.clone(),
        })
        .await
    {
        Ok(ok) => {
            sqlx::query(
                "INSERT INTO whatsapp_message_logs (
                    id, user_id, customer_id, transaction_id, recipient_phone,
                    message_type, delivery_method, message_content, status, provider_message_id
                 ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'AUTO_SENT', $9)",
            )
            .bind(Uuid::new_v4())
            .bind(evt.user_id)
            .bind(customer_id)
            .bind(tx_id)
            .bind(&recipient_phone)
            .bind(msg_type)
            .bind(delivery_method)
            .bind(&message_body)
            .bind(&ok.message_id)
            .execute(pool)
            .await
            .map_err(|e| (e.to_string(), false))?;
            Ok(())
        }
        Err(err) => {
            if err.is_permanent || evt.attempt_count + 1 >= evt.max_attempts {
                let _ = sqlx::query(
                    "INSERT INTO whatsapp_message_logs (
                        id, user_id, customer_id, transaction_id, recipient_phone,
                        message_type, delivery_method, message_content, status, error_message
                     ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'FAILED', $9)",
                )
                .bind(Uuid::new_v4())
                .bind(evt.user_id)
                .bind(customer_id)
                .bind(tx_id)
                .bind(&recipient_phone)
                .bind(msg_type)
                .bind(delivery_method)
                .bind(&message_body)
                .bind(&err.message)
                .execute(pool)
                .await;
            }
            Err((err.message, err.is_permanent))
        }
    }
}
