use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    infrastructure::{
        error::{AppError, AppResult},
        phone::normalize_optional_e164,
        response::{normalize_pagination, PaginationMeta},
    },
    modules::{
        auth::repository::write_audit_log,
        customers::{
            dto::{
                CreateCustomerRequest, CustomerBalanceDto, CustomerDto, DeleteCustomerResultDto,
                ListCustomersQuery, UpdateCustomerRequest,
            },
            model::{CustomerRow, CustomerWithBalanceRow},
        },
        transactions::dto::TransactionSummaryDto,
    },
};

fn to_dto(r: CustomerWithBalanceRow) -> CustomerDto {
    CustomerDto {
        id: r.id,
        name: r.name,
        phone: r.phone,
        whatsapp_phone: r.whatsapp_phone,
        whatsapp_opt_in: r.whatsapp_opt_in,
        whatsapp_opt_in_source: r.whatsapp_opt_in_source,
        whatsapp_opt_in_at: r.whatsapp_opt_in_at,
        whatsapp_opt_out_at: r.whatsapp_opt_out_at,
        is_active: r.is_active,
        remaining_debt: r.remaining_debt,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

pub async fn list_customers(
    pool: &PgPool,
    user_id: Uuid,
    query: ListCustomersQuery,
) -> AppResult<(Vec<CustomerDto>, PaginationMeta)> {
    let (page, per_page, offset) = normalize_pagination(query.page, query.per_page);
    let search = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s));

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM customers
         WHERE user_id = $1
           AND ($2::TEXT IS NULL OR name ILIKE $2 OR phone ILIKE $2 OR whatsapp_phone ILIKE $2)
           AND ($3::BOOLEAN IS NULL OR is_active = $3)",
    )
    .bind(user_id)
    .bind(&search)
    .bind(query.is_active)
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as::<_, CustomerWithBalanceRow>(
        "SELECT c.id, c.user_id, c.name, c.phone, c.whatsapp_phone,
                c.whatsapp_opt_in, c.whatsapp_opt_in_source, c.whatsapp_opt_in_at,
                c.whatsapp_opt_out_at, c.is_active,
                COALESCE(SUM(
                    CASE WHEN t.id IS NOT NULL THEN GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)
                         ELSE 0 END
                ), 0)::BIGINT AS remaining_debt,
                c.created_at, c.updated_at
         FROM customers c
         LEFT JOIN transactions t
           ON t.customer_id = c.id AND t.user_id = c.user_id
          AND t.transaction_status = 'ACTIVE' AND t.transaction_type = 'CREDIT'
         LEFT JOIN (
             SELECT transaction_id, SUM(amount)::BIGINT AS paid
             FROM transaction_payments
             WHERE user_id = $1
             GROUP BY transaction_id
         ) tp ON tp.transaction_id = t.id
         WHERE c.user_id = $1
           AND ($2::TEXT IS NULL OR c.name ILIKE $2 OR c.phone ILIKE $2 OR c.whatsapp_phone ILIKE $2)
           AND ($3::BOOLEAN IS NULL OR c.is_active = $3)
         GROUP BY c.id
         ORDER BY c.is_active DESC, c.name ASC
         LIMIT $4 OFFSET $5",
    )
    .bind(user_id)
    .bind(&search)
    .bind(query.is_active)
    .bind(per_page)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok((
        rows.into_iter().map(to_dto).collect(),
        PaginationMeta::new(page, per_page, total.0),
    ))
}

pub async fn get_customer(
    pool: &PgPool,
    user_id: Uuid,
    customer_id: Uuid,
) -> AppResult<CustomerDto> {
    let row = sqlx::query_as::<_, CustomerWithBalanceRow>(
        "SELECT c.id, c.user_id, c.name, c.phone, c.whatsapp_phone,
                c.whatsapp_opt_in, c.whatsapp_opt_in_source, c.whatsapp_opt_in_at,
                c.whatsapp_opt_out_at, c.is_active,
                COALESCE(SUM(
                    CASE WHEN t.id IS NOT NULL THEN GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)
                         ELSE 0 END
                ), 0)::BIGINT AS remaining_debt,
                c.created_at, c.updated_at
         FROM customers c
         LEFT JOIN transactions t
           ON t.customer_id = c.id AND t.user_id = c.user_id
          AND t.transaction_status = 'ACTIVE' AND t.transaction_type = 'CREDIT'
         LEFT JOIN (
             SELECT transaction_id, SUM(amount)::BIGINT AS paid
             FROM transaction_payments
             WHERE user_id = $2
             GROUP BY transaction_id
         ) tp ON tp.transaction_id = t.id
         WHERE c.id = $1 AND c.user_id = $2
         GROUP BY c.id",
    )
    .bind(customer_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::not_found("Pelanggan tidak ditemukan"))?;

    Ok(to_dto(row))
}

pub async fn create_customer(
    pool: &PgPool,
    user_id: Uuid,
    req: CreateCustomerRequest,
) -> AppResult<CustomerDto> {
    let name = req.name.trim().to_string();
    let phone = normalize_optional_e164(req.phone.as_deref())?;
    let whatsapp_phone = normalize_optional_e164(req.whatsapp_phone.as_deref())?;
    let opt_in = req.whatsapp_opt_in.unwrap_or(false);
    let opt_in_source = if opt_in {
        req.whatsapp_opt_in_source
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| Some("OWNER_RECORDED".to_string()))
    } else {
        None
    };

    let id = Uuid::new_v4();
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO customers (
            id, user_id, name, phone, whatsapp_phone,
            whatsapp_opt_in, whatsapp_opt_in_source, whatsapp_opt_in_at, is_active
         ) VALUES (
            $1, $2, $3, $4, $5,
            $6, $7, CASE WHEN $6 THEN NOW() ELSE NULL END, TRUE
         )",
    )
    .bind(id)
    .bind(user_id)
    .bind(&name)
    .bind(&phone)
    .bind(&whatsapp_phone)
    .bind(opt_in)
    .bind(&opt_in_source)
    .execute(&mut *tx)
    .await?;

    write_audit_log(
        &mut *tx,
        user_id,
        "CUSTOMER_CREATED",
        "customer",
        Some(id),
        json!({ "name": name, "whatsapp_opt_in": opt_in }),
    )
    .await?;
    tx.commit().await?;

    get_customer(pool, user_id, id).await
}

pub async fn update_customer(
    pool: &PgPool,
    user_id: Uuid,
    customer_id: Uuid,
    req: UpdateCustomerRequest,
) -> AppResult<CustomerDto> {
    let mut tx = pool.begin().await?;
    let current = sqlx::query_as::<_, CustomerRow>(
        "SELECT id, user_id, name, phone, whatsapp_phone,
                whatsapp_opt_in, whatsapp_opt_in_source, whatsapp_opt_in_at,
                whatsapp_opt_out_at, is_active, created_at, updated_at
         FROM customers WHERE id = $1 AND user_id = $2 FOR UPDATE",
    )
    .bind(customer_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Pelanggan tidak ditemukan"))?;

    let name = req
        .name
        .map(|s| s.trim().to_string())
        .unwrap_or(current.name);
    let phone = match req.phone {
        Some(opt) => normalize_optional_e164(opt.as_deref())?,
        None => current.phone,
    };
    let whatsapp_phone = match req.whatsapp_phone {
        Some(opt) => normalize_optional_e164(opt.as_deref())?,
        None => current.whatsapp_phone,
    };
    let is_active = req.is_active.unwrap_or(current.is_active);

    let (new_opt_in, opt_in_source, set_opt_in_at, set_opt_out_at) = match req.whatsapp_opt_in {
        Some(true) => {
            let src = req
                .whatsapp_opt_in_source
                .flatten()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .or(current.whatsapp_opt_in_source)
                .or_else(|| Some("OWNER_RECORDED".to_string()));
            (true, src, true, false)
        }
        Some(false) => {
            let src = req
                .whatsapp_opt_in_source
                .flatten()
                .or(current.whatsapp_opt_in_source);
            (false, src, false, current.whatsapp_opt_in)
        }
        None => {
            let src = match req.whatsapp_opt_in_source {
                Some(opt) => opt.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
                None => current.whatsapp_opt_in_source,
            };
            (current.whatsapp_opt_in, src, false, false)
        }
    };

    sqlx::query(
        "UPDATE customers
         SET name = $1,
             phone = $2,
             whatsapp_phone = $3,
             whatsapp_opt_in = $4,
             whatsapp_opt_in_source = $5,
             whatsapp_opt_in_at = CASE
                 WHEN $6 THEN NOW()
                 ELSE whatsapp_opt_in_at
             END,
             whatsapp_opt_out_at = CASE
                 WHEN $7 THEN NOW()
                 WHEN $6 THEN NULL
                 ELSE whatsapp_opt_out_at
             END,
             is_active = $8,
             updated_at = NOW()
         WHERE id = $9 AND user_id = $10",
    )
    .bind(&name)
    .bind(&phone)
    .bind(&whatsapp_phone)
    .bind(new_opt_in)
    .bind(&opt_in_source)
    .bind(set_opt_in_at)
    .bind(set_opt_out_at)
    .bind(is_active)
    .bind(customer_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    write_audit_log(
        &mut *tx,
        user_id,
        "CUSTOMER_UPDATED",
        "customer",
        Some(customer_id),
        json!({
            "whatsapp_opt_in": new_opt_in,
            "is_active": is_active
        }),
    )
    .await?;

    tx.commit().await?;
    get_customer(pool, user_id, customer_id).await
}

pub async fn get_customer_balance(
    pool: &PgPool,
    user_id: Uuid,
    customer_id: Uuid,
) -> AppResult<CustomerBalanceDto> {
    let exists: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM customers WHERE id = $1 AND user_id = $2")
            .bind(customer_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    if exists.is_none() {
        return Err(AppError::not_found("Pelanggan tidak ditemukan"));
    }

    let row: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT
            COALESCE(SUM(t.total_amount), 0)::BIGINT AS total_debt,
            COALESCE(SUM(COALESCE(tp.paid, 0)), 0)::BIGINT AS total_paid,
            COALESCE(SUM(GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)), 0)::BIGINT AS remaining_debt,
            COALESCE(COUNT(*) FILTER (WHERE t.total_amount > COALESCE(tp.paid, 0)), 0)::BIGINT AS unpaid_count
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
    .fetch_one(pool)
    .await?;

    Ok(CustomerBalanceDto {
        customer_id,
        total_debt: row.0,
        total_paid: row.1,
        remaining_debt: row.2,
        unpaid_transaction_count: row.3,
    })
}

pub async fn list_customer_transactions(
    pool: &PgPool,
    user_id: Uuid,
    customer_id: Uuid,
    only_debts: bool,
) -> AppResult<Vec<TransactionSummaryDto>> {
    let exists: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM customers WHERE id = $1 AND user_id = $2")
            .bind(customer_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    if exists.is_none() {
        return Err(AppError::not_found("Pelanggan tidak ditemukan"));
    }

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
           AND t.customer_id = $2
           AND ($3 = FALSE OR (t.transaction_type = 'CREDIT' AND t.transaction_status = 'ACTIVE'))
         ORDER BY t.created_at DESC",
    )
    .bind(user_id)
    .bind(customer_id)
    .bind(only_debts)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

/// Safely deletes an unreferenced customer, or archives one with historical records.
/// Rejects with 409 Conflict if the customer still has unpaid active debt.
pub async fn delete_customer(
    pool: &PgPool,
    user_id: Uuid,
    customer_id: Uuid,
) -> AppResult<(DeleteCustomerResultDto, &'static str)> {
    let mut tx = pool.begin().await?;

    let exists: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM customers WHERE id = $1 AND user_id = $2 FOR UPDATE")
            .bind(customer_id)
            .bind(user_id)
            .fetch_optional(&mut *tx)
            .await?;

    if exists.is_none() {
        return Err(AppError::not_found("Pelanggan tidak ditemukan"));
    }

    let debt_row: (i64,) = sqlx::query_as(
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
    .fetch_one(&mut *tx)
    .await?;

    if debt_row.0 > 0 {
        return Err(AppError::conflict(
            "CUSTOMER_HAS_ACTIVE_DEBT",
            "Pelanggan masih memiliki sisa utang aktif sehingga tidak dapat dihapus",
        ));
    }

    let ref_count: (i64,) = sqlx::query_as(
        "SELECT (
            (SELECT COUNT(*) FROM transactions WHERE user_id = $1 AND customer_id = $2)
            + (SELECT COUNT(*) FROM reminder_jobs WHERE user_id = $1 AND customer_id = $2)
            + (SELECT COUNT(*) FROM whatsapp_message_logs WHERE user_id = $1 AND customer_id = $2)
         )::BIGINT",
    )
    .bind(user_id)
    .bind(customer_id)
    .fetch_one(&mut *tx)
    .await?;

    if ref_count.0 > 0 {
        sqlx::query(
            "UPDATE customers SET is_active = FALSE, updated_at = NOW()
             WHERE id = $1 AND user_id = $2",
        )
        .bind(customer_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "UPDATE reminder_jobs
             SET status = 'CANCELLED',
                 error_message = 'Pelanggan dinonaktifkan',
                 updated_at = NOW()
             WHERE user_id = $1
               AND customer_id = $2
               AND status IN ('PENDING', 'MANUAL_OPENED')",
        )
        .bind(user_id)
        .bind(customer_id)
        .execute(&mut *tx)
        .await?;

        write_audit_log(
            &mut *tx,
            user_id,
            "CUSTOMER_ARCHIVED",
            "customer",
            Some(customer_id),
            json!({ "referenced_records": ref_count.0 }),
        )
        .await?;

        tx.commit().await?;
        return Ok((
            DeleteCustomerResultDto {
                id: customer_id,
                deleted: false,
                archived: true,
            },
            "Pelanggan dinonaktifkan (diarsipkan) karena memiliki riwayat transaksi",
        ));
    }

    sqlx::query("DELETE FROM customers WHERE id = $1 AND user_id = $2")
        .bind(customer_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;

    write_audit_log(
        &mut *tx,
        user_id,
        "CUSTOMER_DELETED",
        "customer",
        Some(customer_id),
        json!({}),
    )
    .await?;

    tx.commit().await?;
    Ok((
        DeleteCustomerResultDto {
            id: customer_id,
            deleted: true,
            archived: false,
        },
        "Pelanggan berhasil dihapus",
    ))
}
