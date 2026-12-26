use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use validator::Validate;

use crate::{
    infrastructure::{error::AppResult, response::ApiResponse},
    middleware::auth::AuthUser,
    modules::auth::{
        dto::{
            ChangePasswordRequest, LoginRequest, LogoutRequest, RefreshRequest, RegisterRequest,
            UpdateProfileRequest,
        },
        service,
    },
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "Auth",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "Registrasi berhasil", body = ApiResponse<AuthResponseDto>),
        (status = 409, description = "Email sudah terdaftar")
    )
)]
pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::register(&state.pool, &state.config, req).await?;
    Ok(ApiResponse::created("Registrasi berhasil", data))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login berhasil", body = ApiResponse<AuthResponseDto>),
        (status = 401, description = "Email atau password salah")
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::login(&state.pool, &state.config, req).await?;
    Ok(ApiResponse::ok("Login berhasil", data))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh",
    tag = "Auth",
    request_body = RefreshRequest,
    responses(
        (status = 200, description = "Token berhasil diperbarui", body = ApiResponse<TokenPairDto>),
        (status = 401, description = "Refresh token tidak valid")
    )
)]
pub async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::refresh(&state.pool, &state.config, &req.refresh_token).await?;
    Ok(ApiResponse::ok("Token berhasil diperbarui", data))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "Auth",
    security(("bearer_auth" = [])),
    request_body = LogoutRequest,
    responses((status = 200, description = "Logout berhasil"))
)]
pub async fn logout(
    State(state): State<AppState>,
    user: AuthUser,
    body: Option<Json<LogoutRequest>>,
) -> AppResult<impl IntoResponse> {
    let rt = body.and_then(|Json(b)| b.refresh_token);
    service::logout(&state.pool, user.user_id, rt.as_deref()).await?;
    Ok(ApiResponse::ok("Logout berhasil", serde_json::json!({})))
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/me",
    tag = "Auth",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Profil akun", body = ApiResponse<UserProfileDto>))
)]
pub async fn get_me(State(state): State<AppState>, user: AuthUser) -> AppResult<impl IntoResponse> {
    let data = service::get_profile(&state.pool, user.user_id).await?;
    Ok(ApiResponse::ok("Profil berhasil diambil", data))
}

#[utoipa::path(
    patch,
    path = "/api/v1/auth/me",
    tag = "Auth",
    security(("bearer_auth" = [])),
    request_body = UpdateProfileRequest,
    responses((status = 200, description = "Profil diperbarui", body = ApiResponse<UserProfileDto>))
)]
pub async fn update_me(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdateProfileRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::update_profile(&state.pool, user.user_id, req).await?;
    Ok(ApiResponse::ok("Profil berhasil diperbarui", data))
}

#[utoipa::path(
    put,
    path = "/api/v1/auth/password",
    tag = "Auth",
    security(("bearer_auth" = [])),
    request_body = ChangePasswordRequest,
    responses((status = 200, description = "Password berhasil diubah"))
)]
pub async fn change_password(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<ChangePasswordRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    service::change_password(&state.pool, user.user_id, req).await?;
    Ok((
        StatusCode::OK,
        ApiResponse::ok("Password berhasil diubah", serde_json::json!({})).1,
    ))
}
