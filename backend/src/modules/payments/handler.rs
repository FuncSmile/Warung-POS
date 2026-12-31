use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    infrastructure::{error::AppResult, response::ApiResponse},
    middleware::auth::AuthUser,
    modules::payments::{
        dto::{CreateCustomerDebtPaymentRequest, CreatePaymentRequest, ListPaymentsQuery},
        service::{self, AddCustomerPaymentOutcome, AddPaymentOutcome},
    },
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/api/v1/transactions/{id}/payments",
    tag = "Payments",
    security(("bearer_auth" = [])),
    request_body = CreatePaymentRequest,
    responses((status = 201, description = "Pembayaran tercatat", body = ApiResponse<PaymentAddedResponseDto>))
)]
pub async fn add_payment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(req): Json<CreatePaymentRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let idem_key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    match service::add_payment(&state.pool, user.user_id, id, req, idem_key).await? {
        AddPaymentOutcome::Created(data) => {
            Ok(ApiResponse::created("Pembayaran berhasil dicatat", *data).into_response())
        }
        AddPaymentOutcome::Replayed { status, body } => {
            let code = StatusCode::from_u16(status as u16).unwrap_or(StatusCode::CREATED);
            Ok((code, Json(body)).into_response())
        }
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/debts/customers/{id}/payments",
    tag = "Payments",
    security(("bearer_auth" = [])),
    request_body = CreateCustomerDebtPaymentRequest,
    responses((status = 201, description = "Pembayaran utang pelanggan tercatat (alokasi FIFO)", body = ApiResponse<CustomerDebtPaymentResponseDto>))
)]
pub async fn add_customer_payment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(req): Json<CreateCustomerDebtPaymentRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let idem_key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    match service::add_customer_payment(&state.pool, user.user_id, id, req, idem_key).await? {
        AddCustomerPaymentOutcome::Created(data) => Ok(
            ApiResponse::created("Pembayaran utang pelanggan berhasil dicatat", *data)
                .into_response(),
        ),
        AddCustomerPaymentOutcome::Replayed { status, body } => {
            let code = StatusCode::from_u16(status as u16).unwrap_or(StatusCode::CREATED);
            Ok((code, Json(body)).into_response())
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/transactions/{id}/payments",
    tag = "Payments",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Daftar pembayaran transaksi", body = ApiResponse<Vec<PaymentRecordDto>>))
)]
pub async fn list_transaction_payments(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::list_transaction_payments(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok("Daftar pembayaran berhasil diambil", data))
}

#[utoipa::path(
    get,
    path = "/api/v1/payments",
    tag = "Payments",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Riwayat pembayaran", body = ApiResponse<Vec<PaymentRecordDto>>))
)]
pub async fn list_payments(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListPaymentsQuery>,
) -> AppResult<impl IntoResponse> {
    let (data, meta) = service::list_payments(&state.pool, user.user_id, query).await?;
    Ok(ApiResponse::paginated(
        "Riwayat pembayaran berhasil diambil",
        data,
        meta,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/payments/{id}",
    tag = "Payments",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Detail pembayaran", body = ApiResponse<PaymentRecordDto>))
)]
pub async fn get_payment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::get_payment(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok("Detail pembayaran berhasil diambil", data))
}
