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
    modules::transactions::{
        dto::{CreateTransactionRequest, ListTransactionsQuery, VoidTransactionRequest},
        service::{self, CreateTxOutcome},
    },
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/api/v1/transactions",
    tag = "Transactions",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Daftar transaksi", body = ApiResponse<Vec<TransactionSummaryDto>>))
)]
pub async fn list_transactions(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListTransactionsQuery>,
) -> AppResult<impl IntoResponse> {
    let (data, meta) = service::list_transactions(&state.pool, user.user_id, query).await?;
    Ok(ApiResponse::paginated(
        "Daftar transaksi berhasil diambil",
        data,
        meta,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/transactions",
    tag = "Transactions",
    security(("bearer_auth" = [])),
    request_body = CreateTransactionRequest,
    responses((status = 201, description = "Transaksi dibuat", body = ApiResponse<TransactionDetailDto>))
)]
pub async fn create_transaction(
    State(state): State<AppState>,
    user: AuthUser,
    headers: HeaderMap,
    Json(req): Json<CreateTransactionRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let idem_key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    match service::create_transaction(&state.pool, user.user_id, req, idem_key).await? {
        CreateTxOutcome::Created(detail) => {
            Ok(ApiResponse::created("Transaksi berhasil dibuat", *detail).into_response())
        }
        CreateTxOutcome::Replayed { status, body } => {
            let code = StatusCode::from_u16(status as u16).unwrap_or(StatusCode::CREATED);
            Ok((code, Json(body)).into_response())
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/transactions/{id}",
    tag = "Transactions",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Detail transaksi", body = ApiResponse<TransactionDetailDto>))
)]
pub async fn get_transaction(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::get_transaction_detail(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok("Detail transaksi berhasil diambil", data))
}

#[utoipa::path(
    post,
    path = "/api/v1/transactions/{id}/void",
    tag = "Transactions",
    security(("bearer_auth" = [])),
    request_body = VoidTransactionRequest,
    responses((status = 200, description = "Transaksi dibatalkan", body = ApiResponse<TransactionDetailDto>))
)]
pub async fn void_transaction(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<VoidTransactionRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::void_transaction(&state.pool, user.user_id, id, &req.reason).await?;
    Ok(ApiResponse::ok("Transaksi berhasil dibatalkan", data))
}
