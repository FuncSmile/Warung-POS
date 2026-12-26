use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::transactions::dto::TransactionSummaryDto;

#[derive(Debug, Deserialize, Default)]
pub struct DailyReportQuery {
    pub date: Option<NaiveDate>,
}

#[derive(Debug, Deserialize, Default)]
pub struct MonthlyReportQuery {
    pub year: Option<i32>,
    pub month: Option<u32>,
}

#[derive(Debug, Deserialize, Default)]
pub struct YearlyReportQuery {
    pub year: Option<i32>,
}

#[derive(Debug, Deserialize, Default)]
pub struct DateRangeQuery {
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct TopProductDto {
    pub product_id: Option<Uuid>,
    pub product_name: String,
    pub total_quantity: i64,
    pub total_revenue: i64,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct ChartPointDto {
    pub label: String,
    pub total_sales: i64,
    pub cash_received: i64,
    pub new_debt: i64,
    pub debt_payments_received: i64,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct PaymentMethodBreakdownDto {
    pub payment_method: String,
    pub total_amount: i64,
    pub payment_count: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PeriodMetricsDto {
    pub total_sales: i64,
    pub cash_received: i64,
    pub new_debt: i64,
    pub debt_payments_received: i64,
    pub transaction_count: i64,
    pub outstanding_debt: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DashboardSummaryDto {
    pub date: NaiveDate,
    pub timezone: String,
    pub total_sales: i64,
    pub cash_received: i64,
    pub new_debt: i64,
    pub debt_payments_received: i64,
    pub transaction_count: i64,
    pub outstanding_debt: i64,
    pub top_products: Vec<TopProductDto>,
    pub recent_transactions: Vec<TransactionSummaryDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DailyReportDto {
    pub date: NaiveDate,
    pub timezone: String,
    pub total_sales: i64,
    pub cash_received: i64,
    pub new_debt: i64,
    pub debt_payments_received: i64,
    pub transaction_count: i64,
    pub outstanding_debt: i64,
    pub top_products: Vec<TopProductDto>,
    pub recent_transactions: Vec<TransactionSummaryDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MonthlyReportDto {
    pub month: u32,
    pub year: i32,
    pub timezone: String,
    pub total_sales: i64,
    pub cash_received: i64,
    pub new_debt: i64,
    pub debt_payments_received: i64,
    pub transaction_count: i64,
    pub outstanding_debt: i64,
    pub chart_points: Vec<ChartPointDto>,
    pub top_products: Vec<TopProductDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct YearlyReportDto {
    pub year: i32,
    pub timezone: String,
    pub total_sales: i64,
    pub cash_received: i64,
    pub new_debt: i64,
    pub debt_payments_received: i64,
    pub transaction_count: i64,
    pub outstanding_debt: i64,
    pub chart_points: Vec<ChartPointDto>,
    pub top_products: Vec<TopProductDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SalesReportDto {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub timezone: String,
    pub metrics: PeriodMetricsDto,
    pub chart_points: Vec<ChartPointDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PaymentReportDto {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub timezone: String,
    pub total_received: i64,
    pub cash_sales_received: i64,
    pub debt_payments_received: i64,
    pub breakdown_by_method: Vec<PaymentMethodBreakdownDto>,
}
