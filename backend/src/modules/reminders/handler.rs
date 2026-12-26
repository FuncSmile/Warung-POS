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
    modules::reminders::{
        dto::{ListRemindersQuery, UpdateReminderSettingsRequest},
        service,
    },
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/api/v1/reminders",
    tag = "Reminders",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Daftar reminder aktif", body = ApiResponse<Vec<ReminderJobDto>>))
)]
pub async fn list_reminders(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListRemindersQuery>,
) -> AppResult<impl IntoResponse> {
    let (data, meta) = service::list_reminders(&state.pool, user.user_id, query, false).await?;
    Ok(ApiResponse::paginated(
        "Daftar reminder berhasil diambil",
        data,
        meta,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/reminders/history",
    tag = "Reminders",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Riwayat reminder", body = ApiResponse<Vec<ReminderJobDto>>))
)]
pub async fn list_history(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListRemindersQuery>,
) -> AppResult<impl IntoResponse> {
    let (data, meta) = service::list_reminders(&state.pool, user.user_id, query, true).await?;
    Ok(ApiResponse::paginated(
        "Riwayat reminder berhasil diambil",
        data,
        meta,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/reminders/settings",
    tag = "Reminders",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Pengaturan reminder", body = ApiResponse<ReminderSettingsDto>))
)]
pub async fn get_settings(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let data = service::get_settings(&state.pool, user.user_id).await?;
    Ok(ApiResponse::ok(
        "Pengaturan reminder berhasil diambil",
        data,
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/reminders/settings",
    tag = "Reminders",
    security(("bearer_auth" = [])),
    request_body = UpdateReminderSettingsRequest,
    responses((status = 200, description = "Pengaturan diperbarui", body = ApiResponse<ReminderSettingsDto>))
)]
pub async fn update_settings(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdateReminderSettingsRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::update_settings(&state.pool, user.user_id, req).await?;
    Ok(ApiResponse::ok(
        "Pengaturan reminder berhasil disimpan",
        data,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/reminders/{id}",
    tag = "Reminders",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Detail reminder", body = ApiResponse<ReminderDetailDto>))
)]
pub async fn get_reminder(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::get_reminder_detail(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok("Detail reminder berhasil diambil", data))
}

#[utoipa::path(
    post,
    path = "/api/v1/reminders/{id}/manual/open",
    tag = "Reminders",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "WhatsApp manual dibuka", body = ApiResponse<ManualOpenResponseDto>))
)]
pub async fn manual_open(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::manual_open(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok("Pesan WhatsApp siap dikirim", data))
}

#[utoipa::path(
    post,
    path = "/api/v1/reminders/{id}/manual/confirm",
    tag = "Reminders",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Pengiriman manual dikonfirmasi", body = ApiResponse<ReminderJobDto>),
        (status = 409, description = "Konflik dengan proses otomatis")
    )
)]
pub async fn manual_confirm(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::manual_confirm(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok(
        "Pengiriman manual berhasil dikonfirmasi",
        data,
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/reminders/{id}/cancel",
    tag = "Reminders",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Reminder dibatalkan", body = ApiResponse<ReminderJobDto>))
)]
pub async fn cancel_reminder(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::cancel_reminder(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok("Reminder berhasil dibatalkan", data))
}
