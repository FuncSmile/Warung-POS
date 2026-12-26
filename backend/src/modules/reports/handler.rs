use axum::{
    extract::{Query, State},
    response::IntoResponse,
};

use crate::{
    infrastructure::{error::AppResult, response::ApiResponse},
    middleware::auth::AuthUser,
    modules::reports::{
        dto::{DailyReportQuery, DateRangeQuery, MonthlyReportQuery, YearlyReportQuery},
        service,
    },
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/api/v1/dashboard/summary",
    tag = "Reports",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Ringkasan dashboard", body = ApiResponse<DashboardSummaryDto>))
)]
pub async fn dashboard_summary(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let data = service::get_dashboard_summary(&state.pool, user.user_id).await?;
    Ok(ApiResponse::ok(
        "Ringkasan dashboard berhasil diambil",
        data,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/reports/daily",
    tag = "Reports",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Laporan harian", body = ApiResponse<DailyReportDto>))
)]
pub async fn daily_report(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DailyReportQuery>,
) -> AppResult<impl IntoResponse> {
    let data = service::get_daily_report(&state.pool, user.user_id, q.date).await?;
    Ok(ApiResponse::ok("Laporan harian berhasil diambil", data))
}

#[utoipa::path(
    get,
    path = "/api/v1/reports/monthly",
    tag = "Reports",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Laporan bulanan", body = ApiResponse<MonthlyReportDto>))
)]
pub async fn monthly_report(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<MonthlyReportQuery>,
) -> AppResult<impl IntoResponse> {
    let data = service::get_monthly_report(&state.pool, user.user_id, q.year, q.month).await?;
    Ok(ApiResponse::ok("Laporan bulanan berhasil diambil", data))
}

#[utoipa::path(
    get,
    path = "/api/v1/reports/yearly",
    tag = "Reports",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Laporan tahunan", body = ApiResponse<YearlyReportDto>))
)]
pub async fn yearly_report(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<YearlyReportQuery>,
) -> AppResult<impl IntoResponse> {
    let data = service::get_yearly_report(&state.pool, user.user_id, q.year).await?;
    Ok(ApiResponse::ok("Laporan tahunan berhasil diambil", data))
}

#[utoipa::path(
    get,
    path = "/api/v1/reports/sales",
    tag = "Reports",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Laporan penjualan", body = ApiResponse<SalesReportDto>))
)]
pub async fn sales_report(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DateRangeQuery>,
) -> AppResult<impl IntoResponse> {
    let data =
        service::get_sales_report(&state.pool, user.user_id, q.start_date, q.end_date).await?;
    Ok(ApiResponse::ok("Laporan penjualan berhasil diambil", data))
}

#[utoipa::path(
    get,
    path = "/api/v1/reports/payments",
    tag = "Reports",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Laporan pembayaran", body = ApiResponse<PaymentReportDto>))
)]
pub async fn payments_report(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DateRangeQuery>,
) -> AppResult<impl IntoResponse> {
    let data =
        service::get_payments_report(&state.pool, user.user_id, q.start_date, q.end_date).await?;
    Ok(ApiResponse::ok("Laporan pembayaran berhasil diambil", data))
}

#[utoipa::path(
    get,
    path = "/api/v1/reports/products",
    tag = "Reports",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Produk terlaris", body = ApiResponse<Vec<TopProductDto>>))
)]
pub async fn products_report(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DateRangeQuery>,
) -> AppResult<impl IntoResponse> {
    let data =
        service::get_products_report(&state.pool, user.user_id, q.start_date, q.end_date, q.limit)
            .await?;
    Ok(ApiResponse::ok(
        "Laporan produk terlaris berhasil diambil",
        data,
    ))
}
