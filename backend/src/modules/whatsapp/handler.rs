use axum::{
    body::Bytes,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use validator::Validate;

use crate::{
    infrastructure::{
        error::{AppError, AppResult},
        response::ApiResponse,
    },
    middleware::auth::AuthUser,
    modules::whatsapp::{
        dto::{
            FonnteWebhookQuery, ListMessagesQuery, TestWhatsAppRequest,
            UpdateWhatsAppSettingsRequest, WebhookVerifyQuery,
        },
        service,
    },
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/api/v1/whatsapp/settings",
    tag = "WhatsApp",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Konfigurasi WhatsApp", body = ApiResponse<WhatsAppSettingsDto>))
)]
pub async fn get_settings(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let data = service::get_settings(&state.pool, user.user_id).await?;
    Ok(ApiResponse::ok(
        "Konfigurasi WhatsApp berhasil diambil",
        data,
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/whatsapp/settings",
    tag = "WhatsApp",
    security(("bearer_auth" = [])),
    request_body = UpdateWhatsAppSettingsRequest,
    responses((status = 200, description = "Konfigurasi diperbarui", body = ApiResponse<WhatsAppSettingsDto>))
)]
pub async fn update_settings(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdateWhatsAppSettingsRequest>,
) -> AppResult<impl IntoResponse> {
    let data = service::update_settings(&state.pool, &state.config, user.user_id, req).await?;
    Ok(ApiResponse::ok(
        "Konfigurasi WhatsApp berhasil disimpan",
        data,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/whatsapp/test",
    tag = "WhatsApp",
    security(("bearer_auth" = [])),
    request_body = TestWhatsAppRequest,
    responses((status = 200, description = "Tes pesan terkirim", body = ApiResponse<TestWhatsAppResponseDto>))
)]
pub async fn test_connection(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<TestWhatsAppRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::send_test_message(
        &state.pool,
        &state.config,
        state.whatsapp_provider.as_ref(),
        user.user_id,
        req,
    )
    .await?;
    Ok(ApiResponse::ok("Pesan uji WhatsApp berhasil dikirim", data))
}

#[utoipa::path(
    get,
    path = "/api/v1/whatsapp/messages",
    tag = "WhatsApp",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Riwayat pesan WhatsApp", body = ApiResponse<Vec<WhatsAppMessageLogDto>>))
)]
pub async fn list_messages(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListMessagesQuery>,
) -> AppResult<impl IntoResponse> {
    let (data, meta) = service::list_messages(&state.pool, user.user_id, query).await?;
    Ok(ApiResponse::paginated(
        "Riwayat pesan WhatsApp berhasil diambil",
        data,
        meta,
    ))
}

/// Meta WhatsApp Webhook verification challenge endpoint.
pub async fn verify_webhook(
    State(state): State<AppState>,
    Query(q): Query<WebhookVerifyQuery>,
) -> Result<impl IntoResponse, AppError> {
    if q.hub_mode.as_deref() == Some("subscribe")
        && q.hub_verify_token.as_deref() == Some(state.config.whatsapp_verify_token.as_str())
    {
        let challenge = q.hub_challenge.unwrap_or_default();
        return Ok((StatusCode::OK, challenge));
    }
    Err(AppError::forbidden("Verifikasi webhook gagal"))
}

/// Meta WhatsApp Webhook receiver with HMAC-SHA256 signature verification and deduplication.
pub async fn receive_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> AppResult<impl IntoResponse> {
    let sig = headers
        .get("x-hub-signature-256")
        .and_then(|v| v.to_str().ok());
    let summary = service::process_webhook_event(&state.pool, &state.config, &body, sig).await?;
    Ok(ApiResponse::ok(
        "Webhook diproses",
        serde_json::json!({
            "processed": summary.processed,
            "duplicates": summary.duplicates,
        }),
    ))
}

/// Fonnte message status webhook receiver with token verification and deduplication.
pub async fn receive_fonnte_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<FonnteWebhookQuery>,
    body: Bytes,
) -> AppResult<impl IntoResponse> {
    let token = headers
        .get("x-webhook-token")
        .and_then(|v| v.to_str().ok())
        .or(q.token.as_deref());
    let summary =
        service::process_fonnte_webhook_event(&state.pool, &state.config, &body, token).await?;
    Ok(ApiResponse::ok(
        "Webhook Fonnte diproses",
        serde_json::json!({
            "processed": summary.processed,
            "duplicates": summary.duplicates,
        }),
    ))
}
