use std::collections::HashMap;

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use chrono_tz::Tz;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    infrastructure::{
        error::{AppError, AppResult},
        phone::{build_click_to_chat_url, format_rupiah},
        response::{normalize_pagination, PaginationMeta},
    },
    modules::{
        debts::dto::{
            CustomerDebtDetailDto, CustomerDebtSummaryDto, CustomerDebtTransactionDto,
            DebtSummaryDto, ListDebtsQuery,
        },
        transactions::{
            dto::{PaymentRecordDto, TransactionItemDto, TransactionSummaryDto},
            service::{get_shop_timezone, naive_date_start_utc},
        },
    },
};

#[derive(Debug, Clone)]
pub struct DebtReminderContext {
    pub total_debt: i64,
    pub total_paid: i64,
    pub remaining_debt: i64,
    pub dates: Vec<String>,
    pub items: Vec<(String, i64)>,
}

#[derive(Debug, FromRow)]
struct DebtTransactionItemRow {
    transaction_id: Uuid,
    id: Uuid,
    product_id: Option<Uuid>,
    product_name: String,
    quantity: i32,
    unit_price: i64,
    subtotal: i64,
}

#[derive(Debug, FromRow)]
struct UnpaidCreditTxRow {
    id: Uuid,
    total_amount: i64,
    total_paid: i64,
    remaining_debt: i64,
    created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct AggregatedItemRow {
    product_name: String,
    total_qty: i64,
}

pub fn format_indonesian_date(date: NaiveDate) -> String {
    let month_name = match date.month() {
        1 => "Januari",
        2 => "Februari",
        3 => "Maret",
        4 => "April",
        5 => "Mei",
        6 => "Juni",
        7 => "Juli",
        8 => "Agustus",
        9 => "September",
        10 => "Oktober",
        11 => "November",
        12 => "Desember",
        _ => "",
    };
    format!("{} {} {}", date.day(), month_name, date.year())
}

pub async fn load_unpaid_debt_reminder_context_conn(
    conn: &mut PgConnection,
    user_id: Uuid,
    customer_id: Uuid,
    tz: Tz,
) -> Result<DebtReminderContext, sqlx::Error> {
    let txs = sqlx::query_as::<_, UnpaidCreditTxRow>(
        "SELECT t.id,
                t.total_amount,
                COALESCE(tp.paid, 0)::BIGINT AS total_paid,
                GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)::BIGINT AS remaining_debt,
                t.created_at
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
           AND t.transaction_type = 'CREDIT'
         ORDER BY t.created_at ASC",
    )
    .bind(user_id)
    .bind(customer_id)
    .fetch_all(&mut *conn)
    .await?;

    let mut total_debt = 0_i64;
    let mut total_paid = 0_i64;
    let mut remaining_debt = 0_i64;
    let mut dates: Vec<String> = Vec::new();
    let mut tx_ids: Vec<Uuid> = Vec::with_capacity(txs.len());

    for row in &txs {
        // Total utang & total dibayar selalu dihitung dari SELURUH transaksi
        // kredit aktif pelanggan (termasuk yang sudah lunas) agar konsisten
        // dengan kartu ringkasan dan riwayat pembayaran.
        total_debt = total_debt.saturating_add(row.total_amount);
        total_paid = total_paid.saturating_add(row.total_paid);
        remaining_debt = remaining_debt.saturating_add(row.remaining_debt);

        if row.remaining_debt <= 0 {
            continue;
        }

        // Detail item & tanggal hanya dari transaksi yang masih ada sisa utang.
        tx_ids.push(row.id);

        let local_date = row.created_at.with_timezone(&tz).date_naive();
        let formatted = format_indonesian_date(local_date);
        if !dates.contains(&formatted) {
            dates.push(formatted);
        }
    }

    let items = if tx_ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as::<_, AggregatedItemRow>(
            "SELECT ti.product_name,
                    COALESCE(SUM(ti.quantity), 0)::BIGINT AS total_qty
             FROM transaction_items ti
             JOIN transactions t ON t.id = ti.transaction_id
             WHERE ti.transaction_id = ANY($1)
             GROUP BY ti.product_name
             ORDER BY MIN(t.created_at) ASC, ti.product_name ASC",
        )
        .bind(&tx_ids)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .map(|r| (r.product_name, r.total_qty))
        .collect()
    };

    Ok(DebtReminderContext {
        total_debt,
        total_paid,
        remaining_debt,
        dates,
        items,
    })
}

pub async fn load_unpaid_debt_reminder_context(
    pool: &PgPool,
    user_id: Uuid,
    customer_id: Uuid,
    tz: Tz,
) -> Result<DebtReminderContext, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    load_unpaid_debt_reminder_context_conn(&mut conn, user_id, customer_id, tz).await
}

pub fn build_debt_reminder_message(ctx: &DebtReminderContext) -> String {
    let dates_text = if ctx.dates.is_empty() {
        "-".to_string()
    } else {
        ctx.dates.join(", ")
    };
    let items_text = if ctx.items.is_empty() {
        "-".to_string()
    } else {
        ctx.items
            .iter()
            .map(|(name, qty)| format!("{}: {}", name, qty))
            .collect::<Vec<_>>()
            .join("\n")
    };

    format!(
        "halo pelanggan Sans!!,\n\n\
Melalui pesan ini, kami ingin menyampaikan pengingat terkait rincian transaksi berikut:\n\n\
• Tanggal: {}\n\
• Kuantitas:\n\
{}\n\
• Total Harga: {}\n\
• Sudah Dibayar: {}\n\
• Sisa Pembayaran: {}\n\n\
Mohon kesediaannya untuk melakukan penyelesaian pembayaran sesuai jadwal yang telah ditentukan. Apabila pembayaran telah dilakukan, silakan abaikan pesan ini atau kirimkan bukti pembayaran untuk proses verifikasi.\n\n\
Terima kasih atas kerja samanya.",
        dates_text,
        items_text,
        format_rupiah(ctx.total_debt),
        format_rupiah(ctx.total_paid),
        format_rupiah(ctx.remaining_debt),
    )
}

pub async fn list_debts(
    pool: &PgPool,
    user_id: Uuid,
    query: ListDebtsQuery,
) -> AppResult<(Vec<CustomerDebtSummaryDto>, PaginationMeta)> {
    let (page, per_page, offset) = normalize_pagination(query.page, query.per_page);
    let search = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s));

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM (
            SELECT c.id
            FROM customers c
            JOIN transactions t ON t.customer_id = c.id AND t.user_id = c.user_id
            LEFT JOIN (
                SELECT transaction_id, SUM(amount)::BIGINT AS paid
                FROM transaction_payments
                WHERE user_id = $1
                GROUP BY transaction_id
            ) tp ON tp.transaction_id = t.id
            WHERE c.user_id = $1
              AND t.transaction_status = 'ACTIVE'
              AND t.transaction_type = 'CREDIT'
              AND ($2::TEXT IS NULL OR c.name ILIKE $2 OR c.whatsapp_phone ILIKE $2)
            GROUP BY c.id
            HAVING SUM(GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)) > 0
         ) sub",
    )
    .bind(user_id)
    .bind(&search)
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as::<_, CustomerDebtSummaryDto>(
        "SELECT c.id AS customer_id,
                c.name AS customer_name,
                c.phone,
                c.whatsapp_phone,
                c.whatsapp_opt_in,
                COALESCE(SUM(t.total_amount), 0)::BIGINT AS total_debt,
                COALESCE(SUM(COALESCE(tp.paid, 0)), 0)::BIGINT AS total_paid,
                COALESCE(SUM(GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)), 0)::BIGINT AS remaining_debt,
                COUNT(*) FILTER (WHERE t.total_amount > COALESCE(tp.paid, 0))::BIGINT AS unpaid_transaction_count,
                MIN(t.created_at) FILTER (WHERE t.total_amount > COALESCE(tp.paid, 0)) AS oldest_unpaid_at
         FROM customers c
         JOIN transactions t ON t.customer_id = c.id AND t.user_id = c.user_id
         LEFT JOIN (
             SELECT transaction_id, SUM(amount)::BIGINT AS paid
             FROM transaction_payments
             WHERE user_id = $1
             GROUP BY transaction_id
         ) tp ON tp.transaction_id = t.id
         WHERE c.user_id = $1
           AND t.transaction_status = 'ACTIVE'
           AND t.transaction_type = 'CREDIT'
           AND ($2::TEXT IS NULL OR c.name ILIKE $2 OR c.whatsapp_phone ILIKE $2)
         GROUP BY c.id
         HAVING SUM(GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)) > 0
         ORDER BY remaining_debt DESC, oldest_unpaid_at ASC
         LIMIT $3 OFFSET $4",
    )
    .bind(user_id)
    .bind(&search)
    .bind(per_page)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok((rows, PaginationMeta::new(page, per_page, total.0)))
}

pub async fn get_debt_summary(pool: &PgPool, user_id: Uuid) -> AppResult<DebtSummaryDto> {
    let tz = get_shop_timezone(pool, user_id).await;
    let today_local = Utc::now().with_timezone(&tz).date_naive();
    let month_start_local =
        chrono::NaiveDate::from_ymd_opt(today_local.year(), today_local.month(), 1)
            .unwrap_or(today_local);

    let today_start = naive_date_start_utc(today_local, tz);
    let tomorrow_start = naive_date_start_utc(today_local + chrono::Duration::days(1), tz);
    let month_start = naive_date_start_utc(month_start_local, tz);

    let outstanding: (i64, i64, i64) = sqlx::query_as(
        "SELECT
            COALESCE(SUM(GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)), 0)::BIGINT,
            COUNT(DISTINCT t.customer_id) FILTER (WHERE t.total_amount > COALESCE(tp.paid, 0))::BIGINT,
            COUNT(*) FILTER (WHERE t.total_amount > COALESCE(tp.paid, 0))::BIGINT
         FROM transactions t
         LEFT JOIN (
             SELECT transaction_id, SUM(amount)::BIGINT AS paid
             FROM transaction_payments
             WHERE user_id = $1
             GROUP BY transaction_id
         ) tp ON tp.transaction_id = t.id
         WHERE t.user_id = $1
           AND t.transaction_status = 'ACTIVE'
           AND t.transaction_type = 'CREDIT'",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    let collected_today: (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(p.amount), 0)::BIGINT
         FROM transaction_payments p
         JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
         WHERE p.user_id = $1
           AND t.transaction_status = 'ACTIVE'
           AND t.transaction_type = 'CREDIT'
           AND p.paid_at >= $2 AND p.paid_at < $3",
    )
    .bind(user_id)
    .bind(today_start)
    .bind(tomorrow_start)
    .fetch_one(pool)
    .await?;

    let collected_month: (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(p.amount), 0)::BIGINT
         FROM transaction_payments p
         JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
         WHERE p.user_id = $1
           AND t.transaction_status = 'ACTIVE'
           AND t.transaction_type = 'CREDIT'
           AND p.paid_at >= $2 AND p.paid_at < $3",
    )
    .bind(user_id)
    .bind(month_start)
    .bind(tomorrow_start)
    .fetch_one(pool)
    .await?;

    Ok(DebtSummaryDto {
        total_outstanding_debt: outstanding.0,
        total_debt_customers: outstanding.1,
        total_unpaid_transactions: outstanding.2,
        collected_today: collected_today.0,
        collected_this_month: collected_month.0,
    })
}

pub async fn get_customer_debt_detail(
    pool: &PgPool,
    user_id: Uuid,
    customer_id: Uuid,
) -> AppResult<CustomerDebtDetailDto> {
    let customer: Option<(String, Option<String>, Option<String>, bool)> = sqlx::query_as(
        "SELECT name, phone, whatsapp_phone, whatsapp_opt_in
         FROM customers WHERE id = $1 AND user_id = $2",
    )
    .bind(customer_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    let Some((customer_name, phone, whatsapp_phone, whatsapp_opt_in)) = customer else {
        return Err(AppError::not_found("Pelanggan tidak ditemukan"));
    };

    let transaction_summaries = sqlx::query_as::<_, TransactionSummaryDto>(
        "SELECT t.id, t.transaction_number, t.customer_id, c.name AS customer_name,
                c.whatsapp_phone AS customer_whatsapp_phone,
                t.transaction_type, t.total_amount,
                COALESCE(tp.paid, 0)::BIGINT AS total_paid,
                GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)::BIGINT AS remaining_debt,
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
           AND t.transaction_status = 'ACTIVE'
           AND t.transaction_type = 'CREDIT'
         ORDER BY t.created_at DESC",
    )
    .bind(user_id)
    .bind(customer_id)
    .fetch_all(pool)
    .await?;

    let transaction_ids: Vec<Uuid> = transaction_summaries.iter().map(|t| t.id).collect();
    let item_rows = if transaction_ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as::<_, DebtTransactionItemRow>(
            "SELECT ti.transaction_id, ti.id, ti.product_id, ti.product_name,
                    ti.quantity, ti.unit_price, ti.subtotal
             FROM transaction_items ti
             JOIN transactions t ON t.id = ti.transaction_id
             WHERE ti.transaction_id = ANY($1) AND t.user_id = $2
             ORDER BY ti.product_name ASC, ti.id ASC",
        )
        .bind(&transaction_ids)
        .bind(user_id)
        .fetch_all(pool)
        .await?
    };

    let mut items_by_transaction: HashMap<Uuid, Vec<TransactionItemDto>> = HashMap::new();
    for row in item_rows {
        items_by_transaction
            .entry(row.transaction_id)
            .or_default()
            .push(TransactionItemDto {
                id: row.id,
                product_id: row.product_id,
                product_name: row.product_name,
                quantity: row.quantity,
                unit_price: row.unit_price,
                subtotal: row.subtotal,
            });
    }

    let transactions: Vec<CustomerDebtTransactionDto> = transaction_summaries
        .into_iter()
        .map(|transaction| {
            let items = items_by_transaction
                .remove(&transaction.id)
                .unwrap_or_default();
            CustomerDebtTransactionDto::from_summary(transaction, items)
        })
        .collect();

    let payment_history = sqlx::query_as::<_, PaymentRecordDto>(
        "SELECT p.id, p.transaction_id, t.transaction_number, c.name AS customer_name,
                p.amount, p.payment_method, p.notes, p.paid_at, p.created_at
         FROM transaction_payments p
         JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
         LEFT JOIN customers c ON c.id = t.customer_id AND c.user_id = p.user_id
         WHERE p.user_id = $1
           AND t.customer_id = $2
           AND t.transaction_status = 'ACTIVE'
           AND t.transaction_type = 'CREDIT'
         ORDER BY p.paid_at DESC",
    )
    .bind(user_id)
    .bind(customer_id)
    .fetch_all(pool)
    .await?;

    let total_debt: i64 = transactions
        .iter()
        .try_fold(0_i64, |acc, t| acc.checked_add(t.total_amount))
        .ok_or_else(|| AppError::unprocessable("AMOUNT_OVERFLOW", "Total utang overflow"))?;
    let total_paid: i64 = transactions
        .iter()
        .try_fold(0_i64, |acc, t| acc.checked_add(t.total_paid))
        .ok_or_else(|| AppError::unprocessable("AMOUNT_OVERFLOW", "Total pembayaran overflow"))?;
    let remaining_debt: i64 = transactions
        .iter()
        .try_fold(0_i64, |acc, t| acc.checked_add(t.remaining_debt))
        .ok_or_else(|| AppError::unprocessable("AMOUNT_OVERFLOW", "Sisa utang overflow"))?;

    let tz = get_shop_timezone(pool, user_id).await;
    let reminder_ctx = load_unpaid_debt_reminder_context(pool, user_id, customer_id, tz).await?;
    let reminder_message = build_debt_reminder_message(&reminder_ctx);
    let click_to_chat_url = whatsapp_phone
        .as_deref()
        .filter(|_| reminder_ctx.remaining_debt > 0)
        .and_then(|p| build_click_to_chat_url(p, &reminder_message).ok());

    Ok(CustomerDebtDetailDto {
        customer_id,
        customer_name,
        phone,
        whatsapp_phone,
        whatsapp_opt_in,
        total_debt,
        total_paid,
        remaining_debt,
        transactions,
        payment_history,
        click_to_chat_url,
        reminder_message,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_indonesian_date() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        assert_eq!(format_indonesian_date(d), "25 Desember 2026");

        let d2 = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
        assert_eq!(format_indonesian_date(d2), "5 Januari 2026");
    }

    #[test]
    fn builds_debt_reminder_message_with_exact_template() {
        let ctx = DebtReminderContext {
            total_debt: 89_000,
            total_paid: 45_000,
            remaining_debt: 44_000,
            dates: vec!["25 Desember 2026".to_string()],
            items: vec![
                ("Good Day Freeze + Ice Roast".to_string(), 5),
                ("Indomie + Telor".to_string(), 3),
            ],
        };
        let msg = build_debt_reminder_message(&ctx);
        assert_eq!(
            msg,
            "halo pelanggan Sans!!,\n\n\
Melalui pesan ini, kami ingin menyampaikan pengingat terkait rincian transaksi berikut:\n\n\
• Tanggal: 25 Desember 2026\n\
• Kuantitas:\n\
Good Day Freeze + Ice Roast: 5\n\
Indomie + Telor: 3\n\
• Total Harga: Rp89.000\n\
• Sudah Dibayar: Rp45.000\n\
• Sisa Pembayaran: Rp44.000\n\n\
Mohon kesediaannya untuk melakukan penyelesaian pembayaran sesuai jadwal yang telah ditentukan. Apabila pembayaran telah dilakukan, silakan abaikan pesan ini atau kirimkan bukti pembayaran untuk proses verifikasi.\n\n\
Terima kasih atas kerja samanya."
        );
    }

    #[test]
    fn builds_debt_reminder_message_with_multiple_dates_and_empty_items() {
        let ctx = DebtReminderContext {
            total_debt: 20_000,
            total_paid: 0,
            remaining_debt: 20_000,
            dates: vec![
                "24 Desember 2026".to_string(),
                "25 Desember 2026".to_string(),
            ],
            items: vec![],
        };
        let msg = build_debt_reminder_message(&ctx);
        assert!(msg.contains("• Tanggal: 24 Desember 2026, 25 Desember 2026\n"));
        assert!(msg.contains(
            "• Kuantitas:\n-\n• Total Harga: Rp20.000\n• Sudah Dibayar: Rp0\n• Sisa Pembayaran: Rp20.000"
        ));
    }
}
