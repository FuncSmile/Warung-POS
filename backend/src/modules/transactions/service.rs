use std::collections::HashMap;

use chrono::{DateTime, NaiveTime, TimeZone, Utc};
use chrono_tz::Tz;
use serde_json::json;
use sqlx::{FromRow, PgPool, Postgres};
use uuid::Uuid;

use crate::{
    infrastructure::{
        error::{AppError, AppResult},
        response::{normalize_pagination, PaginationMeta},
        security::sha256_hex,
    },
    modules::{
        auth::repository::write_audit_log,
        transactions::{
            domain::{
                calculate_payment_status, calculate_remaining_debt, calculate_subtotal,
                calculate_total, validate_payment_method, validate_transaction_type,
                validate_void_reason,
            },
            dto::{
                CreateTransactionRequest, ListTransactionsQuery, PaymentAdjustmentDto,
                PaymentRecordDto, TransactionDetailDto, TransactionItemDto, TransactionSummaryDto,
            },
        },
    },
};

#[derive(Debug, FromRow)]
struct LockedProduct {
    id: Uuid,
    name: String,
    selling_price: i64,
    stock: Option<i32>,
    is_active: bool,
}

#[derive(Debug, FromRow)]
struct LockedTransaction {
    user_id: Uuid,
    customer_id: Option<Uuid>,
    transaction_number: String,
    transaction_type: String,
    total_amount: i64,
    payment_status: String,
    transaction_status: String,
}

#[derive(Debug, FromRow)]
struct ReminderSettingRow {
    is_enabled: bool,
    delivery_mode: String,
    fallback_delay_minutes: i32,
}

#[derive(Debug, FromRow)]
struct IdempotencyRow {
    request_hash: String,
    response_status: i32,
    response_body: serde_json::Value,
}

#[derive(Debug, FromRow)]
struct TxHeaderRow {
    id: Uuid,
    transaction_number: String,
    customer_id: Option<Uuid>,
    customer_name: Option<String>,
    customer_whatsapp_phone: Option<String>,
    transaction_type: String,
    total_amount: i64,
    payment_status: String,
    transaction_status: String,
    notes: Option<String>,
    void_reason: Option<String>,
    voided_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

pub async fn get_shop_timezone(pool: &PgPool, user_id: Uuid) -> Tz {
    let row: Option<(String,)> = sqlx::query_as("SELECT timezone FROM shops WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
    row.and_then(|(s,)| s.parse::<Tz>().ok())
        .unwrap_or(chrono_tz::Asia::Jakarta)
}

pub fn naive_date_start_utc(date: chrono::NaiveDate, tz: Tz) -> DateTime<Utc> {
    let naive_dt = date.and_time(NaiveTime::from_hms_opt(0, 0, 0).unwrap());
    tz.from_local_datetime(&naive_dt)
        .earliest()
        .or_else(|| tz.from_local_datetime(&naive_dt).latest())
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|| Utc.from_utc_datetime(&naive_dt))
}

fn generate_tx_number(tz: Tz) -> String {
    let now_local = Utc::now().with_timezone(&tz);
    let suffix = &Uuid::new_v4().simple().to_string()[..10].to_uppercase();
    format!("TRX-{}-{}", now_local.format("%Y%m%d"), suffix)
}

pub async fn cancel_customer_reminders_if_debt_cleared(
    tx: &mut sqlx::Transaction<'_, Postgres>,
    user_id: Uuid,
    customer_id: Uuid,
) -> Result<u64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)), 0)::BIGINT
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
    .bind(user_id)
    .bind(customer_id)
    .fetch_one(&mut **tx)
    .await?;

    if row.0 == 0 {
        let res = sqlx::query(
            "UPDATE reminder_jobs
             SET status = 'CANCELLED',
                 error_message = 'Utang telah lunas atau dibatalkan',
                 updated_at = NOW()
             WHERE user_id = $1
               AND customer_id = $2
               AND status IN ('PENDING', 'MANUAL_OPENED')",
        )
        .bind(user_id)
        .bind(customer_id)
        .execute(&mut **tx)
        .await?;
        return Ok(res.rows_affected());
    }

    Ok(0)
}

pub(crate) async fn enqueue_or_attach_debt_reminder(
    tx: &mut sqlx::Transaction<'_, Postgres>,
    user_id: Uuid,
    customer_id: Uuid,
    transaction_id: Uuid,
) -> Result<(), sqlx::Error> {
    let setting = sqlx::query_as::<_, ReminderSettingRow>(
        "SELECT is_enabled, delivery_mode, fallback_delay_minutes
         FROM reminder_settings WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await?;

    let Some(setting) = setting else {
        return Ok(());
    };
    if !setting.is_enabled {
        return Ok(());
    }

    // Aggregate rule (BR-006): reuse existing pending reminder for this customer if one exists.
    let existing: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM reminder_jobs
         WHERE user_id = $1 AND customer_id = $2
           AND status IN ('PENDING', 'MANUAL_OPENED')
         ORDER BY created_at ASC
         LIMIT 1
         FOR UPDATE",
    )
    .bind(user_id)
    .bind(customer_id)
    .fetch_optional(&mut **tx)
    .await?;

    let job_id = if let Some((id,)) = existing {
        id
    } else {
        let new_id = Uuid::new_v4();
        let delay = setting.fallback_delay_minutes.max(1) as i64;
        let scheduled_at = match setting.delivery_mode.as_str() {
            "AUTOMATIC_ONLY" => Utc::now(),
            _ => Utc::now() + chrono::Duration::minutes(delay),
        };
        sqlx::query(
            "INSERT INTO reminder_jobs (
                id, user_id, customer_id, reminder_type, delivery_mode, status, scheduled_at
             ) VALUES ($1, $2, $3, 'DEBT_REMINDER', $4, 'PENDING', $5)",
        )
        .bind(new_id)
        .bind(user_id)
        .bind(customer_id)
        .bind(&setting.delivery_mode)
        .bind(scheduled_at)
        .execute(&mut **tx)
        .await?;
        new_id
    };

    sqlx::query(
        "INSERT INTO reminder_job_transactions (reminder_job_id, transaction_id)
         VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(job_id)
    .bind(transaction_id)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub enum CreateTxOutcome {
    Created(Box<TransactionDetailDto>),
    Replayed {
        status: i32,
        body: serde_json::Value,
    },
}

pub async fn create_transaction(
    pool: &PgPool,
    user_id: Uuid,
    req: CreateTransactionRequest,
    idempotency_key: Option<String>,
) -> AppResult<CreateTxOutcome> {
    let tx_type = validate_transaction_type(&req.transaction_type)?;
    let payment_method = match req.payment_method.as_deref() {
        Some(m) if !m.trim().is_empty() => validate_payment_method(m)?,
        _ => "CASH",
    };

    if req.items.is_empty() {
        return Err(AppError::unprocessable(
            "EMPTY_ITEMS",
            "Transaksi harus memiliki minimal satu produk",
        ));
    }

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

    if tx_type == "CREDIT" && req.customer_id.is_none() {
        return Err(AppError::unprocessable(
            "CUSTOMER_REQUIRED",
            "Transaksi utang (CREDIT) wajib memilih pelanggan",
        ));
    }

    // Aggregate duplicate product lines by product_id.
    let mut item_qty_map: HashMap<Uuid, i32> = HashMap::new();
    let mut ordered_product_ids: Vec<Uuid> = Vec::new();
    for item in &req.items {
        if item.quantity <= 0 {
            return Err(AppError::unprocessable(
                "INVALID_QUANTITY",
                "Kuantitas produk harus lebih dari nol",
            ));
        }
        let entry = item_qty_map.entry(item.product_id).or_insert_with(|| {
            ordered_product_ids.push(item.product_id);
            0
        });
        *entry = entry.checked_add(item.quantity).ok_or_else(|| {
            AppError::unprocessable("INVALID_QUANTITY", "Kuantitas terlalu besar")
        })?;
    }

    // Lock products and hash idempotency payload in deterministic order to avoid deadlocks/drift.
    let mut sorted_ids = ordered_product_ids.clone();
    sorted_ids.sort();

    let notes = req
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let canonical_items: Vec<serde_json::Value> = sorted_ids
        .iter()
        .map(|id| json!({ "product_id": id, "quantity": item_qty_map[id] }))
        .collect();
    let canonical = json!({
        "customer_id": req.customer_id,
        "transaction_type": tx_type,
        "payment_method": payment_method,
        "initial_payment": req.initial_payment,
        "notes": notes,
        "items": canonical_items,
    });
    let canonical_str = serde_json::to_string(&canonical)
        .map_err(|_| AppError::internal_msg("Gagal memproses hash idempotensi"))?;
    let request_hash = sha256_hex(&canonical_str);

    let mut db_tx = pool.begin().await?;

    if let Some(ref key) = clean_idem {
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
            .bind(format!("{}:/api/v1/transactions", user_id))
            .bind(key)
            .execute(&mut *db_tx)
            .await?;

        let existing = sqlx::query_as::<_, IdempotencyRow>(
            "SELECT request_hash, response_status, response_body
             FROM idempotency_keys
             WHERE user_id = $1 AND endpoint = '/api/v1/transactions' AND idempotency_key = $2",
        )
        .bind(user_id)
        .bind(key)
        .fetch_optional(&mut *db_tx)
        .await?;

        if let Some(row) = existing {
            if row.request_hash != request_hash {
                return Err(AppError::conflict(
                    "IDEMPOTENCY_KEY_CONFLICT",
                    "Idempotency-Key sudah digunakan dengan payload transaksi berbeda",
                ));
            }
            db_tx.commit().await?;
            return Ok(CreateTxOutcome::Replayed {
                status: row.response_status,
                body: row.response_body,
            });
        }
    }

    // Check customer ownership if provided (FOR SHARE prevents race with delete/archive).
    let mut customer_name: Option<String> = None;
    let mut customer_wa: Option<String> = None;
    if let Some(cid) = req.customer_id {
        let crow: Option<(String, Option<String>, bool)> = sqlx::query_as(
            "SELECT name, whatsapp_phone, is_active FROM customers
             WHERE id = $1 AND user_id = $2
             FOR SHARE",
        )
        .bind(cid)
        .bind(user_id)
        .fetch_optional(&mut *db_tx)
        .await?;

        let Some((name, wa, is_active)) = crow else {
            return Err(AppError::unprocessable(
                "INVALID_CUSTOMER",
                "Pelanggan tidak ditemukan",
            ));
        };
        if !is_active {
            return Err(AppError::unprocessable(
                "INACTIVE_CUSTOMER",
                "Pelanggan tidak aktif",
            ));
        }
        customer_name = Some(name);
        customer_wa = wa;
    }

    let locked_products = sqlx::query_as::<_, LockedProduct>(
        "SELECT id, name, selling_price, stock, is_active
         FROM products
         WHERE user_id = $1 AND id = ANY($2)
         ORDER BY id
         FOR UPDATE",
    )
    .bind(user_id)
    .bind(&sorted_ids)
    .fetch_all(&mut *db_tx)
    .await?;

    let product_map: HashMap<Uuid, LockedProduct> =
        locked_products.into_iter().map(|p| (p.id, p)).collect();

    let mut prepared_items: Vec<(Uuid, String, i32, i64, i64, bool)> = Vec::new();
    let mut subtotals: Vec<i64> = Vec::new();

    for pid in &ordered_product_ids {
        let qty = item_qty_map[pid];
        let product = product_map.get(pid).ok_or_else(|| {
            AppError::unprocessable("PRODUCT_NOT_FOUND", "Produk tidak ditemukan")
        })?;
        if !product.is_active {
            return Err(AppError::unprocessable(
                "INACTIVE_PRODUCT",
                format!("Produk '{}' sedang tidak aktif", product.name),
            ));
        }
        let stock_deducted = product.stock.is_some();
        if let Some(current_stock) = product.stock {
            if current_stock < qty {
                return Err(AppError::unprocessable(
                    "INSUFFICIENT_STOCK",
                    format!(
                        "Stok produk '{}' tidak cukup (tersisa {})",
                        product.name, current_stock
                    ),
                ));
            }
            sqlx::query(
                "UPDATE products SET stock = stock - $1, updated_at = NOW()
                 WHERE id = $2 AND user_id = $3",
            )
            .bind(qty)
            .bind(product.id)
            .bind(user_id)
            .execute(&mut *db_tx)
            .await?;
        }

        let subtotal = calculate_subtotal(product.selling_price, qty)?;
        subtotals.push(subtotal);
        prepared_items.push((
            product.id,
            product.name.clone(),
            qty,
            product.selling_price,
            subtotal,
            stock_deducted,
        ));
    }

    let total_amount = calculate_total(&subtotals)?;

    let (recorded_payment, change_amount) = if tx_type == "CASH" {
        let tendered = req.initial_payment.unwrap_or(total_amount);
        if tendered < total_amount {
            return Err(AppError::unprocessable(
                "INSUFFICIENT_PAYMENT",
                format!(
                    "Jumlah pembayaran tunai ({}) kurang dari total transaksi ({})",
                    tendered, total_amount
                ),
            ));
        }
        (total_amount, tendered - total_amount)
    } else {
        if total_amount <= 0 {
            return Err(AppError::unprocessable(
                "INVALID_CREDIT_AMOUNT",
                "Transaksi utang harus memiliki total lebih dari Rp0",
            ));
        }
        let initial = req.initial_payment.unwrap_or(0);
        if initial < 0 {
            return Err(AppError::unprocessable(
                "INVALID_PAYMENT_AMOUNT",
                "Pembayaran awal tidak boleh negatif",
            ));
        }
        if initial > total_amount {
            return Err(AppError::unprocessable(
                "OVERPAYMENT",
                "Pembayaran awal melebihi total transaksi",
            ));
        }
        if initial >= total_amount {
            return Err(AppError::unprocessable(
                "USE_CASH_FOR_FULL_PAYMENT",
                "Pembayaran penuh harus menggunakan tipe transaksi CASH, bukan CREDIT",
            ));
        }
        (initial, 0)
    };

    let shop_tz_str: Option<String> =
        sqlx::query_scalar("SELECT timezone FROM shops WHERE user_id = $1")
            .bind(user_id)
            .fetch_optional(&mut *db_tx)
            .await?;
    let shop_tz = shop_tz_str
        .and_then(|s| s.parse::<Tz>().ok())
        .unwrap_or(chrono_tz::Asia::Jakarta);

    let payment_status = calculate_payment_status(total_amount, recorded_payment)?;
    let remaining_debt = calculate_remaining_debt(total_amount, recorded_payment)?;
    let tx_id = Uuid::new_v4();
    let tx_number = generate_tx_number(shop_tz);
    let now = Utc::now();

    sqlx::query(
        "INSERT INTO transactions (
            id, user_id, customer_id, transaction_number, transaction_type,
            total_amount, payment_status, transaction_status, notes, created_at, updated_at
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, 'ACTIVE', $8, $9, $9)",
    )
    .bind(tx_id)
    .bind(user_id)
    .bind(req.customer_id)
    .bind(&tx_number)
    .bind(tx_type)
    .bind(total_amount)
    .bind(payment_status.as_str())
    .bind(&notes)
    .bind(now)
    .execute(&mut *db_tx)
    .await?;

    let mut item_dtos = Vec::with_capacity(prepared_items.len());
    for (pid, pname, qty, unit_price, subtotal, stock_deducted) in prepared_items {
        let item_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO transaction_items (
                id, transaction_id, product_id, product_name, quantity, unit_price, subtotal, stock_deducted
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(item_id)
        .bind(tx_id)
        .bind(pid)
        .bind(&pname)
        .bind(qty)
        .bind(unit_price)
        .bind(subtotal)
        .bind(stock_deducted)
        .execute(&mut *db_tx)
        .await?;

        item_dtos.push(TransactionItemDto {
            id: item_id,
            product_id: Some(pid),
            product_name: pname,
            quantity: qty,
            unit_price,
            subtotal,
        });
    }

    let mut payment_dtos = Vec::new();
    if recorded_payment > 0 {
        let payment_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO transaction_payments (
                id, user_id, transaction_id, amount, payment_method, notes, paid_at, created_at
             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $7)",
        )
        .bind(payment_id)
        .bind(user_id)
        .bind(tx_id)
        .bind(recorded_payment)
        .bind(payment_method)
        .bind(if tx_type == "CREDIT" {
            Some("Pembayaran awal".to_string())
        } else {
            None
        })
        .bind(now)
        .execute(&mut *db_tx)
        .await?;

        payment_dtos.push(PaymentRecordDto {
            id: payment_id,
            transaction_id: tx_id,
            transaction_number: Some(tx_number.clone()),
            customer_name: customer_name.clone(),
            amount: recorded_payment,
            payment_method: payment_method.to_string(),
            notes: if tx_type == "CREDIT" {
                Some("Pembayaran awal".to_string())
            } else {
                None
            },
            paid_at: now,
            created_at: now,
        });
    }

    write_audit_log(
        &mut *db_tx,
        user_id,
        "TRANSACTION_CREATED",
        "transaction",
        Some(tx_id),
        json!({
            "transaction_number": tx_number,
            "transaction_type": tx_type,
            "total_amount": total_amount,
            "payment_status": payment_status.as_str(),
        }),
    )
    .await?;

    // Transactional outbox event for async WhatsApp notification (never called inside DB tx).
    sqlx::query(
        "INSERT INTO outbox_events (id, user_id, event_type, aggregate_id, payload)
         VALUES ($1, $2, 'TRANSACTION_CREATED', $3, $4)",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(tx_id)
    .bind(json!({
        "transaction_id": tx_id,
        "customer_id": req.customer_id,
        "transaction_type": tx_type,
        "total_amount": total_amount,
        "initial_payment": recorded_payment,
        "remaining_debt": remaining_debt,
    }))
    .execute(&mut *db_tx)
    .await?;

    if tx_type == "CREDIT" && remaining_debt > 0 {
        if let Some(cid) = req.customer_id {
            enqueue_or_attach_debt_reminder(&mut db_tx, user_id, cid, tx_id).await?;
        }
    }

    let detail = TransactionDetailDto {
        id: tx_id,
        transaction_number: tx_number,
        customer_id: req.customer_id,
        customer_name,
        customer_whatsapp_phone: customer_wa,
        transaction_type: tx_type.to_string(),
        total_amount,
        total_paid: recorded_payment,
        remaining_debt,
        change_amount,
        payment_status: payment_status.as_str().to_string(),
        transaction_status: "ACTIVE".to_string(),
        notes,
        void_reason: None,
        voided_at: None,
        created_at: now,
        updated_at: now,
        items: item_dtos,
        payments: payment_dtos,
        adjustments: vec![],
    };

    if let Some(ref key) = clean_idem {
        let envelope = json!({
            "success": true,
            "message": "Transaksi berhasil dibuat",
            "data": detail,
            "meta": serde_json::Value::Null
        });
        sqlx::query(
            "INSERT INTO idempotency_keys (
                id, user_id, endpoint, idempotency_key, request_hash, response_status, response_body
             ) VALUES ($1, $2, '/api/v1/transactions', $3, $4, 201, $5)",
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(key)
        .bind(&request_hash)
        .bind(&envelope)
        .execute(&mut *db_tx)
        .await?;
    }

    db_tx.commit().await?;
    Ok(CreateTxOutcome::Created(Box::new(detail)))
}

pub async fn list_transactions(
    pool: &PgPool,
    user_id: Uuid,
    query: ListTransactionsQuery,
) -> AppResult<(Vec<TransactionSummaryDto>, PaginationMeta)> {
    let (page, per_page, offset) = normalize_pagination(query.page, query.per_page);
    let tz = get_shop_timezone(pool, user_id).await;

    let start_utc = query.start_date.map(|d| naive_date_start_utc(d, tz));
    let end_utc = query
        .end_date
        .map(|d| naive_date_start_utc(d + chrono::Duration::days(1), tz));
    let search = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s));

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM transactions t
         LEFT JOIN customers c ON c.id = t.customer_id AND c.user_id = t.user_id
         WHERE t.user_id = $1
           AND ($2::TIMESTAMPTZ IS NULL OR t.created_at >= $2)
           AND ($3::TIMESTAMPTZ IS NULL OR t.created_at < $3)
           AND ($4::TEXT IS NULL OR t.transaction_type = UPPER($4))
           AND ($5::TEXT IS NULL OR t.payment_status = UPPER($5))
           AND ($6::TEXT IS NULL OR t.transaction_status = UPPER($6))
           AND ($7::UUID IS NULL OR t.customer_id = $7)
           AND ($8::TEXT IS NULL OR t.transaction_number ILIKE $8 OR c.name ILIKE $8)",
    )
    .bind(user_id)
    .bind(start_utc)
    .bind(end_utc)
    .bind(&query.transaction_type)
    .bind(&query.payment_status)
    .bind(&query.transaction_status)
    .bind(query.customer_id)
    .bind(&search)
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as::<_, TransactionSummaryDto>(
        "SELECT t.id, t.transaction_number, t.customer_id, c.name AS customer_name,
                c.whatsapp_phone AS customer_whatsapp_phone,
                t.transaction_type, t.total_amount,
                COALESCE(tp.paid, 0)::BIGINT AS total_paid,
                CASE WHEN t.transaction_status = 'VOIDED' THEN 0
                     ELSE GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)
                END::BIGINT AS remaining_debt,
                t.payment_status, t.transaction_status, t.notes, t.created_at
         FROM transactions t
         LEFT JOIN customers c ON c.id = t.customer_id AND c.user_id = t.user_id
         LEFT JOIN (
             SELECT transaction_id, SUM(amount)::BIGINT AS paid
             FROM transaction_payments
             WHERE user_id = $1
             GROUP BY transaction_id
         ) tp ON tp.transaction_id = t.id
         WHERE t.user_id = $1
           AND ($2::TIMESTAMPTZ IS NULL OR t.created_at >= $2)
           AND ($3::TIMESTAMPTZ IS NULL OR t.created_at < $3)
           AND ($4::TEXT IS NULL OR t.transaction_type = UPPER($4))
           AND ($5::TEXT IS NULL OR t.payment_status = UPPER($5))
           AND ($6::TEXT IS NULL OR t.transaction_status = UPPER($6))
           AND ($7::UUID IS NULL OR t.customer_id = $7)
           AND ($8::TEXT IS NULL OR t.transaction_number ILIKE $8 OR c.name ILIKE $8)
         ORDER BY t.created_at DESC
         LIMIT $9 OFFSET $10",
    )
    .bind(user_id)
    .bind(start_utc)
    .bind(end_utc)
    .bind(&query.transaction_type)
    .bind(&query.payment_status)
    .bind(&query.transaction_status)
    .bind(query.customer_id)
    .bind(&search)
    .bind(per_page)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok((rows, PaginationMeta::new(page, per_page, total.0)))
}

pub async fn get_transaction_detail(
    pool: &PgPool,
    user_id: Uuid,
    transaction_id: Uuid,
) -> AppResult<TransactionDetailDto> {
    let header = sqlx::query_as::<_, TxHeaderRow>(
        "SELECT t.id, t.transaction_number, t.customer_id, c.name AS customer_name,
                c.whatsapp_phone AS customer_whatsapp_phone,
                t.transaction_type, t.total_amount, t.payment_status, t.transaction_status,
                t.notes, t.void_reason, t.voided_at, t.created_at, t.updated_at
         FROM transactions t
         LEFT JOIN customers c ON c.id = t.customer_id AND c.user_id = t.user_id
         WHERE t.id = $1 AND t.user_id = $2",
    )
    .bind(transaction_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::not_found("Transaksi tidak ditemukan"))?;

    let items = sqlx::query_as::<_, TransactionItemDto>(
        "SELECT id, product_id, product_name, quantity, unit_price, subtotal
         FROM transaction_items WHERE transaction_id = $1",
    )
    .bind(transaction_id)
    .fetch_all(pool)
    .await?;

    let payments = sqlx::query_as::<_, PaymentRecordDto>(
        "SELECT p.id, p.transaction_id,
                $2::TEXT AS transaction_number,
                $3::TEXT AS customer_name,
                p.amount, p.payment_method, p.notes, p.paid_at, p.created_at
         FROM transaction_payments p
         WHERE p.transaction_id = $1 AND p.user_id = $4
         ORDER BY p.paid_at ASC",
    )
    .bind(transaction_id)
    .bind(&header.transaction_number)
    .bind(&header.customer_name)
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let adjustments = sqlx::query_as::<_, PaymentAdjustmentDto>(
        "SELECT id, transaction_id, adjustment_type, amount, reason, created_at
         FROM transaction_payment_adjustments
         WHERE transaction_id = $1 AND user_id = $2
         ORDER BY created_at ASC",
    )
    .bind(transaction_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let total_paid: i64 = payments
        .iter()
        .try_fold(0_i64, |acc, p| acc.checked_add(p.amount))
        .ok_or_else(|| AppError::unprocessable("AMOUNT_OVERFLOW", "Total pembayaran overflow"))?;
    let remaining_debt = if header.transaction_status == "VOIDED" {
        0
    } else {
        (header.total_amount - total_paid).max(0)
    };

    Ok(TransactionDetailDto {
        id: header.id,
        transaction_number: header.transaction_number,
        customer_id: header.customer_id,
        customer_name: header.customer_name,
        customer_whatsapp_phone: header.customer_whatsapp_phone,
        transaction_type: header.transaction_type,
        total_amount: header.total_amount,
        total_paid,
        remaining_debt,
        change_amount: 0,
        payment_status: header.payment_status,
        transaction_status: header.transaction_status,
        notes: header.notes,
        void_reason: header.void_reason,
        voided_at: header.voided_at,
        created_at: header.created_at,
        updated_at: header.updated_at,
        items,
        payments,
        adjustments,
    })
}

pub async fn void_transaction(
    pool: &PgPool,
    user_id: Uuid,
    transaction_id: Uuid,
    reason_raw: &str,
) -> AppResult<TransactionDetailDto> {
    let reason = validate_void_reason(reason_raw)?;
    let mut db_tx = pool.begin().await?;

    let locked = sqlx::query_as::<_, LockedTransaction>(
        "SELECT user_id, customer_id, transaction_number, transaction_type,
                total_amount, payment_status, transaction_status
         FROM transactions
         WHERE id = $1 AND user_id = $2
         FOR UPDATE",
    )
    .bind(transaction_id)
    .bind(user_id)
    .fetch_optional(&mut *db_tx)
    .await?
    .ok_or_else(|| AppError::not_found("Transaksi tidak ditemukan"))?;

    if locked.transaction_status == "VOIDED" {
        return Err(AppError::conflict(
            "ALREADY_VOIDED",
            "Transaksi sudah dibatalkan sebelumnya",
        ));
    }

    // Restore stock ONLY for items whose stock was actually deducted at creation time.
    let items: Vec<(Option<Uuid>, i32, bool)> = sqlx::query_as(
        "SELECT product_id, quantity, stock_deducted FROM transaction_items WHERE transaction_id = $1",
    )
    .bind(transaction_id)
    .fetch_all(&mut *db_tx)
    .await?;

    for (pid_opt, qty, stock_deducted) in items {
        if stock_deducted {
            if let Some(pid) = pid_opt {
                sqlx::query(
                    "UPDATE products
                     SET stock = LEAST(stock::BIGINT + $1::BIGINT, 2147483647)::INTEGER,
                         updated_at = NOW()
                     WHERE id = $2 AND user_id = $3 AND stock IS NOT NULL",
                )
                .bind(qty)
                .bind(pid)
                .bind(user_id)
                .execute(&mut *db_tx)
                .await?;
            }
        }
    }

    // Never delete payment records: create explicit VOID_REFUND adjustment (BR-005).
    let paid_sum: (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(amount), 0)::BIGINT
         FROM transaction_payments
         WHERE transaction_id = $1 AND user_id = $2",
    )
    .bind(transaction_id)
    .bind(user_id)
    .fetch_one(&mut *db_tx)
    .await?;

    if paid_sum.0 > 0 {
        sqlx::query(
            "INSERT INTO transaction_payment_adjustments (
                id, user_id, transaction_id, adjustment_type, amount, reason, created_by
             ) VALUES ($1, $2, $3, 'VOID_REFUND', $4, $5, $6)",
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(transaction_id)
        .bind(paid_sum.0)
        .bind(&reason)
        .bind(user_id)
        .execute(&mut *db_tx)
        .await?;
    }

    sqlx::query(
        "UPDATE transactions
         SET transaction_status = 'VOIDED',
             void_reason = $1,
             voided_at = NOW(),
             voided_by = $2,
             updated_at = NOW()
         WHERE id = $3 AND user_id = $4",
    )
    .bind(&reason)
    .bind(user_id)
    .bind(transaction_id)
    .bind(user_id)
    .execute(&mut *db_tx)
    .await?;

    if let Some(cid) = locked.customer_id {
        cancel_customer_reminders_if_debt_cleared(&mut db_tx, user_id, cid).await?;
    }

    write_audit_log(
        &mut *db_tx,
        user_id,
        "TRANSACTION_VOIDED",
        "transaction",
        Some(transaction_id),
        json!({
            "transaction_number": locked.transaction_number,
            "reason": reason,
            "refund_adjustment": paid_sum.0,
        }),
    )
    .await?;

    sqlx::query(
        "INSERT INTO outbox_events (id, user_id, event_type, aggregate_id, payload)
         VALUES ($1, $2, 'TRANSACTION_VOIDED', $3, $4)",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(transaction_id)
    .bind(json!({
        "transaction_id": transaction_id,
        "reason": reason,
        "previous_total": locked.total_amount,
        "previous_status": locked.payment_status,
        "transaction_type": locked.transaction_type,
        "refund_adjustment": paid_sum.0,
        "owner_id": locked.user_id,
    }))
    .execute(&mut *db_tx)
    .await?;

    db_tx.commit().await?;
    get_transaction_detail(pool, user_id, transaction_id).await
}
