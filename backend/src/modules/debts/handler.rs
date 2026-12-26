use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
};
use uuid::Uuid;

use crate::{
    infrastructure::{error::AppResult, response::ApiResponse},
    middleware::auth::AuthUser,
    modules::debts::{dto::ListDebtsQuery, service},
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/api/v1/debts",
    tag = "Debts",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Daftar pelanggan berutang", body = ApiResponse<Vec<CustomerDebtSummaryDto>>))
)]
pub async fn list_debts(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListDebtsQuery>,
) -> AppResult<impl IntoResponse> {
    let (data, meta) = service::list_debts(&state.pool, user.user_id, query).await?;
    Ok(ApiResponse::paginated(
        "Daftar utang pelanggan berhasil diambil",
        data,
        meta,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/debts/summary",
    tag = "Debts",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Ringkasan utang", body = ApiResponse<DebtSummaryDto>))
)]
pub async fn debt_summary(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let data = service::get_debt_summary(&state.pool, user.user_id).await?;
    Ok(ApiResponse::ok("Ringkasan utang berhasil diambil", data))
}

#[utoipa::path(
    get,
    path = "/api/v1/debts/customers/{id}",
    tag = "Debts",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Detail utang pelanggan", body = ApiResponse<CustomerDebtDetailDto>))
)]
pub async fn customer_debt_detail(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::get_customer_debt_detail(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok(
        "Detail utang pelanggan berhasil diambil",
        data,
    ))
}
