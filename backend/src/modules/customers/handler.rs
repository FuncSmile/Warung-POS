use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    infrastructure::{error::AppResult, response::ApiResponse},
    middleware::auth::AuthUser,
    modules::customers::{
        dto::{CreateCustomerRequest, ListCustomersQuery, UpdateCustomerRequest},
        service,
    },
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/api/v1/customers",
    tag = "Customers",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Daftar pelanggan", body = ApiResponse<Vec<CustomerDto>>))
)]
pub async fn list_customers(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListCustomersQuery>,
) -> AppResult<impl IntoResponse> {
    let (data, meta) = service::list_customers(&state.pool, user.user_id, query).await?;
    Ok(ApiResponse::paginated(
        "Daftar pelanggan berhasil diambil",
        data,
        meta,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/customers",
    tag = "Customers",
    security(("bearer_auth" = [])),
    request_body = CreateCustomerRequest,
    responses((status = 201, description = "Pelanggan dibuat", body = ApiResponse<CustomerDto>))
)]
pub async fn create_customer(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateCustomerRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::create_customer(&state.pool, user.user_id, req).await?;
    Ok(ApiResponse::created("Pelanggan berhasil ditambahkan", data))
}

#[utoipa::path(
    get,
    path = "/api/v1/customers/{id}",
    tag = "Customers",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Detail pelanggan", body = ApiResponse<CustomerDto>))
)]
pub async fn get_customer(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::get_customer(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok("Detail pelanggan berhasil diambil", data))
}

#[utoipa::path(
    patch,
    path = "/api/v1/customers/{id}",
    tag = "Customers",
    security(("bearer_auth" = [])),
    request_body = UpdateCustomerRequest,
    responses((status = 200, description = "Pelanggan diperbarui", body = ApiResponse<CustomerDto>))
)]
pub async fn update_customer(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCustomerRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::update_customer(&state.pool, user.user_id, id, req).await?;
    Ok(ApiResponse::ok("Pelanggan berhasil diperbarui", data))
}

#[utoipa::path(
    get,
    path = "/api/v1/customers/{id}/transactions",
    tag = "Customers",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Riwayat transaksi pelanggan", body = ApiResponse<Vec<TransactionSummaryDto>>))
)]
pub async fn customer_transactions(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::list_customer_transactions(&state.pool, user.user_id, id, false).await?;
    Ok(ApiResponse::ok(
        "Riwayat transaksi pelanggan berhasil diambil",
        data,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/customers/{id}/debts",
    tag = "Customers",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Daftar utang pelanggan", body = ApiResponse<Vec<TransactionSummaryDto>>))
)]
pub async fn customer_debts(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::list_customer_transactions(&state.pool, user.user_id, id, true).await?;
    Ok(ApiResponse::ok(
        "Daftar utang pelanggan berhasil diambil",
        data,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/customers/{id}/balance",
    tag = "Customers",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Saldo utang pelanggan", body = ApiResponse<CustomerBalanceDto>))
)]
pub async fn customer_balance(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::get_customer_balance(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok(
        "Saldo utang pelanggan berhasil diambil",
        data,
    ))
}

#[utoipa::path(
    delete,
    path = "/api/v1/customers/{id}",
    tag = "Customers",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Pelanggan dihapus atau diarsipkan", body = ApiResponse<DeleteCustomerResultDto>),
        (status = 409, description = "Pelanggan masih memiliki utang aktif")
    )
)]
pub async fn delete_customer(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let (data, msg) = service::delete_customer(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok(msg, data))
}
