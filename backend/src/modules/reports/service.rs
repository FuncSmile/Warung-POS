use chrono::{DateTime, Datelike, NaiveDate, Utc};
use chrono_tz::Tz;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    infrastructure::error::{AppError, AppResult},
    modules::{
        reports::dto::{
            ChartPointDto, DailyReportDto, DashboardSummaryDto, MonthlyReportDto,
            PaymentMethodBreakdownDto, PaymentReportDto, PeriodMetricsDto, SalesReportDto,
            TopProductDto, YearlyReportDto,
        },
        transactions::{
            dto::TransactionSummaryDto,
            service::{get_shop_timezone, naive_date_start_utc},
        },
    },
};

fn date_range_to_utc(
    start_date: NaiveDate,
    end_date: NaiveDate,
    tz: Tz,
) -> (DateTime<Utc>, DateTime<Utc>) {
    let start_utc = naive_date_start_utc(start_date, tz);
    let end_utc = naive_date_start_utc(end_date + chrono::Duration::days(1), tz);
    (start_utc, end_utc)
}

fn validate_range(start_date: NaiveDate, end_date: NaiveDate) -> AppResult<()> {
    if end_date < start_date {
        return Err(AppError::unprocessable(
            "INVALID_DATE_RANGE",
            "Tanggal akhir tidak boleh lebih awal dari tanggal awal",
        ));
    }
    Ok(())
}

/// Single authoritative financial calculation used by BOTH dashboard and reports (PRD Section 15.3).
pub async fn compute_period_metrics(
    pool: &PgPool,
    user_id: Uuid,
    start_utc: DateTime<Utc>,
    end_utc: DateTime<Utc>,
) -> AppResult<PeriodMetricsDto> {
    let sales_row: (i64, i64, i64) = sqlx::query_as(
        "SELECT
            COALESCE(SUM(total_amount), 0)::BIGINT AS total_sales,
            COALESCE(SUM(total_amount) FILTER (WHERE transaction_type = 'CREDIT'), 0)::BIGINT AS new_debt,
            COUNT(*)::BIGINT AS tx_count
         FROM transactions
         WHERE user_id = $1
           AND transaction_status = 'ACTIVE'
           AND created_at >= $2 AND created_at < $3",
    )
    .bind(user_id)
    .bind(start_utc)
    .bind(end_utc)
    .fetch_one(pool)
    .await?;

    let payments_row: (i64, i64) = sqlx::query_as(
        "SELECT
            COALESCE(SUM(p.amount), 0)::BIGINT AS cash_received,
            COALESCE(SUM(p.amount) FILTER (WHERE t.transaction_type = 'CREDIT'), 0)::BIGINT AS debt_payments
         FROM transaction_payments p
         JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
         WHERE p.user_id = $1
           AND t.transaction_status = 'ACTIVE'
           AND p.paid_at >= $2 AND p.paid_at < $3",
    )
    .bind(user_id)
    .bind(start_utc)
    .bind(end_utc)
    .fetch_one(pool)
    .await?;

    let outstanding_row: (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(GREATEST(t.total_amount - COALESCE(tp.paid, 0), 0)), 0)::BIGINT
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

    Ok(PeriodMetricsDto {
        total_sales: sales_row.0,
        cash_received: payments_row.0,
        new_debt: sales_row.1,
        debt_payments_received: payments_row.1,
        transaction_count: sales_row.2,
        outstanding_debt: outstanding_row.0,
    })
}

pub async fn get_top_products(
    pool: &PgPool,
    user_id: Uuid,
    start_utc: DateTime<Utc>,
    end_utc: DateTime<Utc>,
    limit: i64,
) -> AppResult<Vec<TopProductDto>> {
    let safe_limit = limit.clamp(1, 50);
    let rows = sqlx::query_as::<_, TopProductDto>(
        "SELECT ti.product_id,
                ti.product_name,
                COALESCE(SUM(ti.quantity), 0)::BIGINT AS total_quantity,
                COALESCE(SUM(ti.subtotal), 0)::BIGINT AS total_revenue
         FROM transaction_items ti
         JOIN transactions t ON t.id = ti.transaction_id
         WHERE t.user_id = $1
           AND t.transaction_status = 'ACTIVE'
           AND t.created_at >= $2 AND t.created_at < $3
         GROUP BY ti.product_id, ti.product_name
         ORDER BY total_quantity DESC, total_revenue DESC
         LIMIT $4",
    )
    .bind(user_id)
    .bind(start_utc)
    .bind(end_utc)
    .bind(safe_limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

async fn get_recent_transactions(
    pool: &PgPool,
    user_id: Uuid,
    start_utc: DateTime<Utc>,
    end_utc: DateTime<Utc>,
    limit: i64,
) -> AppResult<Vec<TransactionSummaryDto>> {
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
           AND t.created_at >= $2 AND t.created_at < $3
         ORDER BY t.created_at DESC
         LIMIT $4",
    )
    .bind(user_id)
    .bind(start_utc)
    .bind(end_utc)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

async fn get_daily_chart_series(
    pool: &PgPool,
    user_id: Uuid,
    start_date: NaiveDate,
    end_date: NaiveDate,
    tz: Tz,
) -> AppResult<Vec<ChartPointDto>> {
    let (start_utc, end_utc) = date_range_to_utc(start_date, end_date, tz);
    let tz_name = tz.name();

    let rows = sqlx::query_as::<_, ChartPointDto>(
        "WITH days AS (
            SELECT generate_series($2::date, $3::date, interval '1 day')::date AS day
         ),
         sales AS (
            SELECT (created_at AT TIME ZONE $4)::date AS day,
                   COALESCE(SUM(total_amount), 0)::BIGINT AS total_sales,
                   COALESCE(SUM(total_amount) FILTER (WHERE transaction_type = 'CREDIT'), 0)::BIGINT AS new_debt
            FROM transactions
            WHERE user_id = $1 AND transaction_status = 'ACTIVE'
              AND created_at >= $5 AND created_at < $6
            GROUP BY day
         ),
         payments AS (
            SELECT (p.paid_at AT TIME ZONE $4)::date AS day,
                   COALESCE(SUM(p.amount), 0)::BIGINT AS cash_received,
                   COALESCE(SUM(p.amount) FILTER (WHERE t.transaction_type = 'CREDIT'), 0)::BIGINT AS debt_payments
            FROM transaction_payments p
            JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
            WHERE p.user_id = $1 AND t.transaction_status = 'ACTIVE'
              AND p.paid_at >= $5 AND p.paid_at < $6
            GROUP BY day
         )
         SELECT to_char(d.day, 'YYYY-MM-DD') AS label,
                COALESCE(s.total_sales, 0)::BIGINT AS total_sales,
                COALESCE(p.cash_received, 0)::BIGINT AS cash_received,
                COALESCE(s.new_debt, 0)::BIGINT AS new_debt,
                COALESCE(p.debt_payments, 0)::BIGINT AS debt_payments_received
         FROM days d
         LEFT JOIN sales s ON s.day = d.day
         LEFT JOIN payments p ON p.day = d.day
         ORDER BY d.day ASC",
    )
    .bind(user_id)
    .bind(start_date)
    .bind(end_date)
    .bind(tz_name)
    .bind(start_utc)
    .bind(end_utc)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

async fn get_monthly_chart_series(
    pool: &PgPool,
    user_id: Uuid,
    year: i32,
    tz: Tz,
) -> AppResult<Vec<ChartPointDto>> {
    let start_date = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
    let end_date = NaiveDate::from_ymd_opt(year, 12, 31).unwrap();
    let (start_utc, end_utc) = date_range_to_utc(start_date, end_date, tz);
    let tz_name = tz.name();

    let rows = sqlx::query_as::<_, ChartPointDto>(
        "WITH months AS (
            SELECT generate_series(1, 12) AS month_num
         ),
         sales AS (
            SELECT EXTRACT(MONTH FROM (created_at AT TIME ZONE $2))::int AS month_num,
                   COALESCE(SUM(total_amount), 0)::BIGINT AS total_sales,
                   COALESCE(SUM(total_amount) FILTER (WHERE transaction_type = 'CREDIT'), 0)::BIGINT AS new_debt
            FROM transactions
            WHERE user_id = $1 AND transaction_status = 'ACTIVE'
              AND created_at >= $3 AND created_at < $4
            GROUP BY month_num
         ),
         payments AS (
            SELECT EXTRACT(MONTH FROM (p.paid_at AT TIME ZONE $2))::int AS month_num,
                   COALESCE(SUM(p.amount), 0)::BIGINT AS cash_received,
                   COALESCE(SUM(p.amount) FILTER (WHERE t.transaction_type = 'CREDIT'), 0)::BIGINT AS debt_payments
            FROM transaction_payments p
            JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
            WHERE p.user_id = $1 AND t.transaction_status = 'ACTIVE'
              AND p.paid_at >= $3 AND p.paid_at < $4
            GROUP BY month_num
         )
         SELECT LPAD(m.month_num::text, 2, '0') AS label,
                COALESCE(s.total_sales, 0)::BIGINT AS total_sales,
                COALESCE(p.cash_received, 0)::BIGINT AS cash_received,
                COALESCE(s.new_debt, 0)::BIGINT AS new_debt,
                COALESCE(p.debt_payments, 0)::BIGINT AS debt_payments_received
         FROM months m
         LEFT JOIN sales s ON s.month_num = m.month_num
         LEFT JOIN payments p ON p.month_num = m.month_num
         ORDER BY m.month_num ASC",
    )
    .bind(user_id)
    .bind(tz_name)
    .bind(start_utc)
    .bind(end_utc)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_dashboard_summary(pool: &PgPool, user_id: Uuid) -> AppResult<DashboardSummaryDto> {
    let tz = get_shop_timezone(pool, user_id).await;
    let today = Utc::now().with_timezone(&tz).date_naive();
    let (start_utc, end_utc) = date_range_to_utc(today, today, tz);
    let metrics = compute_period_metrics(pool, user_id, start_utc, end_utc).await?;
    let top_products = get_top_products(pool, user_id, start_utc, end_utc, 5).await?;
    let recent_transactions =
        get_recent_transactions(pool, user_id, start_utc, end_utc, 10).await?;

    Ok(DashboardSummaryDto {
        date: today,
        timezone: tz.name().to_string(),
        total_sales: metrics.total_sales,
        cash_received: metrics.cash_received,
        new_debt: metrics.new_debt,
        debt_payments_received: metrics.debt_payments_received,
        transaction_count: metrics.transaction_count,
        outstanding_debt: metrics.outstanding_debt,
        top_products,
        recent_transactions,
    })
}

pub async fn get_daily_report(
    pool: &PgPool,
    user_id: Uuid,
    date_opt: Option<NaiveDate>,
) -> AppResult<DailyReportDto> {
    let tz = get_shop_timezone(pool, user_id).await;
    let date = date_opt.unwrap_or_else(|| Utc::now().with_timezone(&tz).date_naive());
    let (start_utc, end_utc) = date_range_to_utc(date, date, tz);
    let metrics = compute_period_metrics(pool, user_id, start_utc, end_utc).await?;
    let top_products = get_top_products(pool, user_id, start_utc, end_utc, 10).await?;
    let recent_transactions =
        get_recent_transactions(pool, user_id, start_utc, end_utc, 20).await?;

    Ok(DailyReportDto {
        date,
        timezone: tz.name().to_string(),
        total_sales: metrics.total_sales,
        cash_received: metrics.cash_received,
        new_debt: metrics.new_debt,
        debt_payments_received: metrics.debt_payments_received,
        transaction_count: metrics.transaction_count,
        outstanding_debt: metrics.outstanding_debt,
        top_products,
        recent_transactions,
    })
}

pub async fn get_monthly_report(
    pool: &PgPool,
    user_id: Uuid,
    year_opt: Option<i32>,
    month_opt: Option<u32>,
) -> AppResult<MonthlyReportDto> {
    let tz = get_shop_timezone(pool, user_id).await;
    let today = Utc::now().with_timezone(&tz).date_naive();
    let year = year_opt.unwrap_or_else(|| today.year());
    let month = month_opt.unwrap_or_else(|| today.month());
    if !(1..=12).contains(&month) {
        return Err(AppError::unprocessable(
            "INVALID_MONTH",
            "Bulan harus bernilai antara 1 dan 12",
        ));
    }
    let start_date = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| AppError::unprocessable("INVALID_DATE", "Tanggal bulan tidak valid"))?;
    let next_month_start = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .ok_or_else(|| AppError::unprocessable("INVALID_DATE", "Tanggal akhir bulan tidak valid"))?;
    let end_date = next_month_start - chrono::Duration::days(1);

    let (start_utc, end_utc) = date_range_to_utc(start_date, end_date, tz);
    let metrics = compute_period_metrics(pool, user_id, start_utc, end_utc).await?;
    let chart_points = get_daily_chart_series(pool, user_id, start_date, end_date, tz).await?;
    let top_products = get_top_products(pool, user_id, start_utc, end_utc, 10).await?;

    Ok(MonthlyReportDto {
        month,
        year,
        timezone: tz.name().to_string(),
        total_sales: metrics.total_sales,
        cash_received: metrics.cash_received,
        new_debt: metrics.new_debt,
        debt_payments_received: metrics.debt_payments_received,
        transaction_count: metrics.transaction_count,
        outstanding_debt: metrics.outstanding_debt,
        chart_points,
        top_products,
    })
}

pub async fn get_yearly_report(
    pool: &PgPool,
    user_id: Uuid,
    year_opt: Option<i32>,
) -> AppResult<YearlyReportDto> {
    let tz = get_shop_timezone(pool, user_id).await;
    let year = year_opt.unwrap_or_else(|| Utc::now().with_timezone(&tz).year());
    let start_date = NaiveDate::from_ymd_opt(year, 1, 1)
        .ok_or_else(|| AppError::unprocessable("INVALID_YEAR", "Tahun tidak valid"))?;
    let end_date = NaiveDate::from_ymd_opt(year, 12, 31)
        .ok_or_else(|| AppError::unprocessable("INVALID_YEAR", "Tahun tidak valid"))?;
    let (start_utc, end_utc) = date_range_to_utc(start_date, end_date, tz);

    let metrics = compute_period_metrics(pool, user_id, start_utc, end_utc).await?;
    let chart_points = get_monthly_chart_series(pool, user_id, year, tz).await?;
    let top_products = get_top_products(pool, user_id, start_utc, end_utc, 10).await?;

    Ok(YearlyReportDto {
        year,
        timezone: tz.name().to_string(),
        total_sales: metrics.total_sales,
        cash_received: metrics.cash_received,
        new_debt: metrics.new_debt,
        debt_payments_received: metrics.debt_payments_received,
        transaction_count: metrics.transaction_count,
        outstanding_debt: metrics.outstanding_debt,
        chart_points,
        top_products,
    })
}

pub async fn get_sales_report(
    pool: &PgPool,
    user_id: Uuid,
    start_opt: Option<NaiveDate>,
    end_opt: Option<NaiveDate>,
) -> AppResult<SalesReportDto> {
    let tz = get_shop_timezone(pool, user_id).await;
    let today = Utc::now().with_timezone(&tz).date_naive();
    let end_date = end_opt.unwrap_or(today);
    let start_date = start_opt.unwrap_or_else(|| end_date - chrono::Duration::days(6));
    validate_range(start_date, end_date)?;

    let (start_utc, end_utc) = date_range_to_utc(start_date, end_date, tz);
    let metrics = compute_period_metrics(pool, user_id, start_utc, end_utc).await?;
    let chart_points = get_daily_chart_series(pool, user_id, start_date, end_date, tz).await?;

    Ok(SalesReportDto {
        start_date,
        end_date,
        timezone: tz.name().to_string(),
        metrics,
        chart_points,
    })
}

pub async fn get_payments_report(
    pool: &PgPool,
    user_id: Uuid,
    start_opt: Option<NaiveDate>,
    end_opt: Option<NaiveDate>,
) -> AppResult<PaymentReportDto> {
    let tz = get_shop_timezone(pool, user_id).await;
    let today = Utc::now().with_timezone(&tz).date_naive();
    let end_date = end_opt.unwrap_or(today);
    let start_date = start_opt.unwrap_or_else(|| end_date - chrono::Duration::days(6));
    validate_range(start_date, end_date)?;

    let (start_utc, end_utc) = date_range_to_utc(start_date, end_date, tz);
    let totals: (i64, i64, i64) = sqlx::query_as(
        "SELECT
            COALESCE(SUM(p.amount), 0)::BIGINT,
            COALESCE(SUM(p.amount) FILTER (WHERE t.transaction_type = 'CASH'), 0)::BIGINT,
            COALESCE(SUM(p.amount) FILTER (WHERE t.transaction_type = 'CREDIT'), 0)::BIGINT
         FROM transaction_payments p
         JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
         WHERE p.user_id = $1
           AND t.transaction_status = 'ACTIVE'
           AND p.paid_at >= $2 AND p.paid_at < $3",
    )
    .bind(user_id)
    .bind(start_utc)
    .bind(end_utc)
    .fetch_one(pool)
    .await?;

    let breakdown = sqlx::query_as::<_, PaymentMethodBreakdownDto>(
        "SELECT p.payment_method,
                COALESCE(SUM(p.amount), 0)::BIGINT AS total_amount,
                COUNT(*)::BIGINT AS payment_count
         FROM transaction_payments p
         JOIN transactions t ON t.id = p.transaction_id AND t.user_id = p.user_id
         WHERE p.user_id = $1
           AND t.transaction_status = 'ACTIVE'
           AND p.paid_at >= $2 AND p.paid_at < $3
         GROUP BY p.payment_method
         ORDER BY total_amount DESC",
    )
    .bind(user_id)
    .bind(start_utc)
    .bind(end_utc)
    .fetch_all(pool)
    .await?;

    Ok(PaymentReportDto {
        start_date,
        end_date,
        timezone: tz.name().to_string(),
        total_received: totals.0,
        cash_sales_received: totals.1,
        debt_payments_received: totals.2,
        breakdown_by_method: breakdown,
    })
}

pub async fn get_products_report(
    pool: &PgPool,
    user_id: Uuid,
    start_opt: Option<NaiveDate>,
    end_opt: Option<NaiveDate>,
    limit: Option<i64>,
) -> AppResult<Vec<TopProductDto>> {
    let tz = get_shop_timezone(pool, user_id).await;
    let today = Utc::now().with_timezone(&tz).date_naive();
    let end_date = end_opt.unwrap_or(today);
    let start_date = start_opt.unwrap_or_else(|| end_date - chrono::Duration::days(29));
    validate_range(start_date, end_date)?;

    let (start_utc, end_utc) = date_range_to_utc(start_date, end_date, tz);
    get_top_products(pool, user_id, start_utc, end_utc, limit.unwrap_or(20)).await
}
