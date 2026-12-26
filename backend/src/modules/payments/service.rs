use chrono::Utc;
use serde_json::json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    infrastructure::{
        error::{AppError, AppResult},
        response::{normalize_pagination, PaginationMeta},
        security::sha256_hex,
    },
    modules::{
        auth::repository::write_audit_log,
        payments::dto::{CreatePaymentRequest, ListPaymentsQuery, PaymentAddedResponseDto},
        transactions::{
            domain::{
                calculate_payment_status, calculate_remaining_debt, validate_new_payment,
                validate_payment_method,
            },
            dto::PaymentRecordDto,
            service::{
                cancel_customer_reminders_if_debt_cleared, get_shop_timezone, naive_date_start_utc,
            },
        },
    },
};

#[derive(Debug, FromRow)]
struct IdempotencyRow {
    request_hash: String,
    response_status: i32,
    response_body: serde_json::Value,
}

#[derive(Debug, FromRow)]
struct LockedTxForPayment {
    id: Uuid,
    customer_id: Option<Uuid>,
    transaction_number: String,
    transaction_type: String,
    total_amount: i64,
    transaction_status: String,
}

pub enum AddPaymentOutcome {
    Created(Box<PaymentAddedResponseDto>),
    Replayed {
        status: i32,
        body: serde_json::Value,
    },
}

/// Atomic payment addition matching PRD Section 10.2 pseudocode with Idempotency-Key protection.
pub async fn add_payment(
    pool: &PgPool,
    user_id: Uuid,
    transaction_id: Uuid,
    req: CreatePaymentRequest,
    idempotency_key: Option<String>,
) -> AppResult<AddPaymentOutcome> {
    let payment_method = match req.payment_method.as_deref() {
        Some(m) if !m.trim().is_empty() => validate_payment_method(m)?,
        _ => "CASH",
    };

    let clean_idem = idempotency_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    if let Some(ref key) = clean_idem {
        if key.len() > 128 {
            return Err(AppError::bad_request(
                "Idempotency-Key maksimal 128 karakter",
            ));
        }
    }

    let notes = req
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let endpoint = format!("/api/v1/transactions/{}/payments", transaction_id);
    let canonical = json!({
        "transaction_id": transaction_id,
        "amount": req.amount,
        "payment_method": payment_method,
        "notes": notes,
    });
    let canonical_str = serde_json::to_string(&canonical)
        .map_err(|_| AppError::internal_msg("Gagal memproses hash idempotensi"))?;
    let request_hash = sha256_hex(&canonical_str);

    let mut db_tx = pool.begin().await?;

    if let Some(ref key) = clean_idem {
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
            .bind(format!("{}:{}", user_id, endpoint))
            .bind(key)
            .execute(&mut *db_tx)
            .await?;

        let existing = sqlx::query_as::<_, IdempotencyRow>(
            "SELECT request_hash, response_status, response_body
             FROM idempotency_keys
             WHERE user_id = $1 AND endpoint = $2 AND idempotency_key = $3",
        )
        .bind(user_id)
        .bind(&endpoint)
        .bind(key)
        .fetch_optional(&mut *db_tx)
        .await?;

        if let Some(row) = existing {
            if row.request_hash != request_hash {
                return Err(AppError::conflict(
                    "IDEMPOTENCY_KEY_CONFLICT",
                    "Idempotency-Key sudah digunakan dengan payload pembayaran berbeda",
                ));
            }
            db_tx.commit().await?;
            return Ok(AddPaymentOutcome::Replayed {
                status: row.response_status,
                body: row.response_body,
            });
        }
    }

    // 1. Lock transaction row.
    let tx_row = sqlx::query_as::<_, LockedTxForPayment>(
        "SELECT id, customer_id, transaction_number, transaction_type, total_amount, transaction_status
         FROM transactions
         WHERE id = $1 AND user_id = $2
         FOR UPDATE",
    )
    .bind(transaction_id)
    .bind(user_id)
    .fetch_optional(&mut *db_tx)
    .await?
    .ok_or_else(|| AppError::not_found("Transaksi tidak ditemukan"))?;

    // 2. Verify transaction is ACTIVE and CREDIT.
    if tx_row.transaction_status != "ACTIVE" {
        return Err(AppError::unprocessable(
            "TRANSACTION_VOIDED",
            "Tidak dapat menambahkan pembayaran pada transaksi yang sudah dibatalkan",
        ));
    }
    if tx_row.transaction_type != "CREDIT" {
        return Err(AppError::unprocessable(
            "NOT_CREDIT_TRANSACTION",
            "Pembayaran cicilan hanya berlaku untuk transaksi utang (CREDIT)",
        ));
    }

    // 3. Calculate current total_paid & remaining_debt from payment records.
    let paid_row: (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(amount), 0)::BIGINT
         FROM transaction_payments
         WHERE transaction_id = $1 AND user_id = $2",
    )
    .bind(transaction_id)
    .bind(user_id)
    .fetch_one(&mut *db_tx)
    .await?;

    let current_paid = paid_row.0;
    let remaining_before = calculate_remaining_debt(tx_row.total_amount, current_paid)?;

    // 4. Validate amount > 0 and <= remaining_debt.
    validate_new_payment(remaining_before, req.amount)?;

    let payment_id = Uuid::new_v4();
    let now = Utc::now();

    // 5. Insert immutable payment record.
    sqlx::query(
        "INSERT INTO transaction_payments (
            id, user_id, transaction_id, amount, payment_method, notes, paid_at, created_at
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $7)",
    )
    .bind(payment_id)
    .bind(user_id)
    .bind(transaction_id)
    .bind(req.amount)
    .bind(payment_method)
    .bind(&notes)
    .bind(now)
    .execute(&mut *db_tx)
    .await?;

    // 6. Recalculate total_paid & update payment_status atomically.
    let new_total_paid = current_paid
        .checked_add(req.amount)
        .ok_or_else(|| AppError::unprocessable("AMOUNT_OVERFLOW", "Total pembayaran overflow"))?;
    let new_remaining = calculate_remaining_debt(tx_row.total_amount, new_total_paid)?;
    let new_status = calculate_payment_status(tx_row.total_amount, new_total_paid)?;

    sqlx::query(
        "UPDATE transactions SET payment_status = $1, updated_at = NOW()
         WHERE id = $2 AND user_id = $3",
    )
    .bind(new_status.as_str())
    .bind(transaction_id)
    .bind(user_id)
    .execute(&mut *db_tx)
    .await?;

    let customer_name: Option<String> = if let Some(cid) = tx_row.customer_id {
        sqlx::query_scalar("SELECT name FROM customers WHERE id = $1 AND user_id = $2")
            .bind(cid)
            .bind(user_id)
            .fetch_optional(&mut *db_tx)
            .await?
    } else {
        None
    };

    // 7. Cancel pending reminders if customer's entire active debt is now 0.
    let cancelled_reminders = if let Some(cid) = tx_row.customer_id {
        cancel_customer_reminders_if_debt_cleared(&mut db_tx, user_id, cid).await?
    } else {
        0
    };

    write_audit_log(
        &mut *db_tx,
        user_id,
        "PAYMENT_RECORDED",
        "payment",
        Some(payment_id),
        json!({
            "transaction_id": transaction_id,
            "amount": req.amount,
            "payment_method": payment_method,
            "new_remaining_debt": new_remaining,
            "new_payment_status": new_status.as_str(),
        }),
    )
    .await?;

    // 8. Create transactional outbox event for async WhatsApp confirmation.
    sqlx::query(
        "INSERT INTO outbox_events (id, user_id, event_type, aggregate_id, payload)
         VALUES ($1, $2, 'PAYMENT_RECORDED', $3, $4)",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(payment_id)
    .bind(json!({
        "payment_id": payment_id,
        "transaction_id": transaction_id,
        "customer_id": tx_row.customer_id,
        "amount": req.amount,
        "total_paid": new_total_paid,
        "remaining_debt": new_remaining,
        "payment_status": new_status.as_str(),
    }))
    .execute(&mut *db_tx)
    .await?;

    let response = PaymentAddedResponseDto {
        payment: PaymentRecordDto {
            id: payment_id,
            transaction_id,
            transaction_number: Some(tx_row.transaction_number.clone()),
            customer_name,
            amount: req.amount,
            payment_method: payment_method.to_string(),
            notes,
            paid_at: now,
            created_at: now,
        },
        transaction_id: tx_row.id,
        transaction_number: tx_row.transaction_number,
        total_amount: tx_row.total_amount,
        total_paid: new_total_paid,
        remaining_debt: new_remaining,
        payment_status: new_status.as_str().to_string(),
        cancelled_reminders: cancelled_reminders as i64,
    };

    if let Some(ref key) = clean_idem {
        let envelope = json!({
            "success": true,
            "message": "Pembayaran berhasil dicatat",
            "data": response,
            "meta": serde_json::Value::Null
        });
        sqlx::query(
            "INSERT INTO idempotency_keys (
                id, user_id, endpoint, idempotency_key, request_hash, response_status, response_body
             ) VALUES ($1, $2, $3, $4, $5, 201, $6)",
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(&endpoint)
        .bind(key)
        .bind(&request_hash)
        .bind(&envelope)
        .execute(&mut *db_tx)
        .await?;
    }

    db_tx.commit().await?;

    Ok(AddPaymentOutcome::Created(Box::new(response)))
}

pub async fn list_transaction_payments(
    pool: &PgPool,
    user_id: Uuid,
    transaction_id: Uuid,
) -> AppResult<Vec<PaymentRecordDto>> {
    let exists: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM transactions WHERE id = $1 AND user_id = $2")
            .bind(transaction_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    if exists.is_none() {
        return Err(AppError::not_found("Transaksi tidak ditemukan"));
    }

    let rows = sqlx::query_as::<_, PaymentRecordDto>(
        "SELECT p.id, p.transaction_id, t.transaction_number, c.name AS customer_name,
                p.amount, p.payment_method, p.notes, p.paid_at, p.created_at
         FROM transaction_payments p
         JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
         LEFT JOIN customers c ON c.id = t.customer_id AND c.user_id = p.user_id
         WHERE p.transaction_id = $1 AND p.user_id = $2
         ORDER BY p.paid_at ASC",
    )
    .bind(transaction_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn list_payments(
    pool: &PgPool,
    user_id: Uuid,
    query: ListPaymentsQuery,
) -> AppResult<(Vec<PaymentRecordDto>, PaginationMeta)> {
    let (page, per_page, offset) = normalize_pagination(query.page, query.per_page);
    let tz = get_shop_timezone(pool, user_id).await;
    let start_utc = query.start_date.map(|d| naive_date_start_utc(d, tz));
    let end_utc = query
        .end_date
        .map(|d| naive_date_start_utc(d + chrono::Duration::days(1), tz));

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*)
         FROM transaction_payments p
         JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
         WHERE p.user_id = $1
           AND t.transaction_status = 'ACTIVE'
           AND ($2::TIMESTAMPTZ IS NULL OR p.paid_at >= $2)
           AND ($3::TIMESTAMPTZ IS NULL OR p.paid_at < $3)
           AND ($4::TEXT IS NULL OR p.payment_method = UPPER($4))
           AND ($5::UUID IS NULL OR t.customer_id = $5)",
    )
    .bind(user_id)
    .bind(start_utc)
    .bind(end_utc)
    .bind(&query.payment_method)
    .bind(query.customer_id)
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as::<_, PaymentRecordDto>(
        "SELECT p.id, p.transaction_id, t.transaction_number, c.name AS customer_name,
                p.amount, p.payment_method, p.notes, p.paid_at, p.created_at
         FROM transaction_payments p
         JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
         LEFT JOIN customers c ON c.id = t.customer_id AND c.user_id = p.user_id
         WHERE p.user_id = $1
           AND t.transaction_status = 'ACTIVE'
           AND ($2::TIMESTAMPTZ IS NULL OR p.paid_at >= $2)
           AND ($3::TIMESTAMPTZ IS NULL OR p.paid_at < $3)
           AND ($4::TEXT IS NULL OR p.payment_method = UPPER($4))
           AND ($5::UUID IS NULL OR t.customer_id = $5)
         ORDER BY p.paid_at DESC
         LIMIT $6 OFFSET $7",
    )
    .bind(user_id)
    .bind(start_utc)
    .bind(end_utc)
    .bind(&query.payment_method)
    .bind(query.customer_id)
    .bind(per_page)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok((rows, PaginationMeta::new(page, per_page, total.0)))
}

pub async fn get_payment(
    pool: &PgPool,
    user_id: Uuid,
    payment_id: Uuid,
) -> AppResult<PaymentRecordDto> {
    sqlx::query_as::<_, PaymentRecordDto>(
        "SELECT p.id, p.transaction_id, t.transaction_number, c.name AS customer_name,
                p.amount, p.payment_method, p.notes, p.paid_at, p.created_at
         FROM transaction_payments p
         JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
         LEFT JOIN customers c ON c.id = t.customer_id AND c.user_id = p.user_id
         WHERE p.id = $1 AND p.user_id = $2",
    )
    .bind(payment_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::not_found("Pembayaran tidak ditemukan"))
}
