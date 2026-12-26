use chrono::Utc;
use chrono_tz::Tz;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    infrastructure::{
        error::{AppError, AppResult},
        phone::normalize_optional_e164,
        security::{
            generate_token, hash_password, sha256_hex, validate_password_policy, verify_password,
            verify_token,
        },
    },
    modules::auth::{
        dto::{
            AuthResponseDto, ChangePasswordRequest, LoginRequest, RegisterRequest, ShopDto,
            TokenPairDto, UpdateProfileRequest, UserProfileDto,
        },
        repository,
    },
};

fn build_profile_dto(
    user_id: Uuid,
    name: String,
    email: String,
    created_at: chrono::DateTime<Utc>,
    shop: ShopDto,
) -> UserProfileDto {
    UserProfileDto {
        id: user_id,
        name,
        email,
        shop,
        created_at,
    }
}

pub async fn register(
    pool: &PgPool,
    config: &AppConfig,
    req: RegisterRequest,
) -> AppResult<AuthResponseDto> {
    let email = req.email.trim().to_lowercase();
    let name = req.name.trim().to_string();
    let shop_name = req.shop_name.trim().to_string();

    validate_password_policy(&req.password)?;

    if repository::find_user_by_email(pool, &email)
        .await?
        .is_some()
    {
        return Err(AppError::conflict(
            "EMAIL_ALREADY_EXISTS",
            "Email sudah terdaftar",
        ));
    }

    let password_hash = hash_password(&req.password)?;
    let user_id = Uuid::new_v4();
    let shop_id = Uuid::new_v4();
    let now = Utc::now();

    let (access_token, _) = generate_token(
        user_id,
        &email,
        "access",
        &config.jwt_access_secret,
        config.jwt_access_ttl_secs,
    )?;
    let (refresh_token, refresh_exp) = generate_token(
        user_id,
        &email,
        "refresh",
        &config.jwt_refresh_secret,
        config.jwt_refresh_ttl_secs,
    )?;
    let refresh_hash = sha256_hex(&refresh_token);

    let mut tx = pool.begin().await?;

    sqlx::query(
        "INSERT INTO users (id, name, email, password_hash, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $5)",
    )
    .bind(user_id)
    .bind(&name)
    .bind(&email)
    .bind(&password_hash)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref db_err) if db_err.code().as_deref() == Some("23505") => {
            AppError::conflict("EMAIL_ALREADY_EXISTS", "Email sudah terdaftar")
        }
        other => AppError::from(other),
    })?;

    sqlx::query(
        "INSERT INTO shops (id, user_id, name, timezone, created_at, updated_at)
         VALUES ($1, $2, $3, 'Asia/Jakarta', $4, $4)",
    )
    .bind(shop_id)
    .bind(user_id)
    .bind(&shop_name)
    .bind(now)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO whatsapp_settings (id, user_id, provider, is_enabled, connection_status)
         VALUES ($1, $2, 'FONNTE', FALSE, 'NOT_CONNECTED')",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO reminder_settings
         (id, user_id, is_enabled, delivery_mode, fallback_enabled, fallback_delay_minutes)
         VALUES ($1, $2, FALSE, 'MANUAL_ONLY', FALSE, 60)",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    repository::insert_refresh_token(&mut *tx, user_id, &refresh_hash, refresh_exp).await?;
    repository::write_audit_log(
        &mut *tx,
        user_id,
        "USER_REGISTERED",
        "user",
        Some(user_id),
        json!({ "shop_name": shop_name }),
    )
    .await?;

    tx.commit().await?;

    Ok(AuthResponseDto {
        user: build_profile_dto(
            user_id,
            name,
            email,
            now,
            ShopDto {
                id: shop_id,
                name: shop_name,
                phone: None,
                address: None,
                timezone: "Asia/Jakarta".to_string(),
            },
        ),
        tokens: TokenPairDto {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: config.jwt_access_ttl_secs,
        },
    })
}

pub async fn login(
    pool: &PgPool,
    config: &AppConfig,
    req: LoginRequest,
) -> AppResult<AuthResponseDto> {
    let email = req.email.trim().to_lowercase();
    let user = repository::find_user_by_email(pool, &email)
        .await?
        .ok_or_else(|| AppError::unauthorized("Email atau password salah"))?;

    if !verify_password(&req.password, &user.password_hash) {
        return Err(AppError::unauthorized("Email atau password salah"));
    }

    let shop = repository::find_shop_by_user_id(pool, user.id)
        .await?
        .ok_or_else(|| AppError::internal_msg("Profil toko tidak ditemukan"))?;

    let (access_token, _) = generate_token(
        user.id,
        &user.email,
        "access",
        &config.jwt_access_secret,
        config.jwt_access_ttl_secs,
    )?;
    let (refresh_token, refresh_exp) = generate_token(
        user.id,
        &user.email,
        "refresh",
        &config.jwt_refresh_secret,
        config.jwt_refresh_ttl_secs,
    )?;
    let refresh_hash = sha256_hex(&refresh_token);

    repository::insert_refresh_token(pool, user.id, &refresh_hash, refresh_exp).await?;

    Ok(AuthResponseDto {
        user: build_profile_dto(
            user.id,
            user.name,
            user.email,
            user.created_at,
            ShopDto {
                id: shop.id,
                name: shop.name,
                phone: shop.phone,
                address: shop.address,
                timezone: shop.timezone,
            },
        ),
        tokens: TokenPairDto {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: config.jwt_access_ttl_secs,
        },
    })
}

pub async fn refresh(
    pool: &PgPool,
    config: &AppConfig,
    refresh_token: &str,
) -> AppResult<TokenPairDto> {
    let claims = verify_token(refresh_token, &config.jwt_refresh_secret, "refresh")?;
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::unauthorized("Refresh token tidak valid"))?;
    let old_hash = sha256_hex(refresh_token);

    let mut tx = pool.begin().await?;
    let existing = repository::find_refresh_token_for_update(&mut tx, &old_hash)
        .await?
        .ok_or_else(|| AppError::unauthorized("Refresh token tidak dikenali"))?;

    if existing.user_id != user_id {
        return Err(AppError::unauthorized("Refresh token tidak valid"));
    }
    if existing.revoked_at.is_some() {
        return Err(AppError::unauthorized("Refresh token telah dicabut"));
    }
    if existing.expires_at <= Utc::now() {
        return Err(AppError::unauthorized("Refresh token telah kedaluwarsa"));
    }

    repository::revoke_refresh_token(&mut *tx, &old_hash).await?;

    let (new_access, _) = generate_token(
        user_id,
        &claims.email,
        "access",
        &config.jwt_access_secret,
        config.jwt_access_ttl_secs,
    )?;
    let (new_refresh, new_refresh_exp) = generate_token(
        user_id,
        &claims.email,
        "refresh",
        &config.jwt_refresh_secret,
        config.jwt_refresh_ttl_secs,
    )?;
    let new_hash = sha256_hex(&new_refresh);
    repository::insert_refresh_token(&mut *tx, user_id, &new_hash, new_refresh_exp).await?;

    tx.commit().await?;

    Ok(TokenPairDto {
        access_token: new_access,
        refresh_token: new_refresh,
        token_type: "Bearer".to_string(),
        expires_in: config.jwt_access_ttl_secs,
    })
}

pub async fn logout(pool: &PgPool, user_id: Uuid, refresh_token: Option<&str>) -> AppResult<()> {
    if let Some(rt) = refresh_token.filter(|s| !s.trim().is_empty()) {
        let hash = sha256_hex(rt);
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = NOW()
             WHERE token_hash = $1 AND user_id = $2 AND revoked_at IS NULL",
        )
        .bind(hash)
        .bind(user_id)
        .execute(pool)
        .await?;
    } else {
        repository::revoke_all_user_refresh_tokens(pool, user_id).await?;
    }
    Ok(())
}

pub async fn get_profile(pool: &PgPool, user_id: Uuid) -> AppResult<UserProfileDto> {
    let user = repository::find_user_by_id(pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengguna tidak ditemukan"))?;
    let shop = repository::find_shop_by_user_id(pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Toko tidak ditemukan"))?;

    Ok(build_profile_dto(
        user.id,
        user.name,
        user.email,
        user.created_at,
        ShopDto {
            id: shop.id,
            name: shop.name,
            phone: shop.phone,
            address: shop.address,
            timezone: shop.timezone,
        },
    ))
}

pub async fn update_profile(
    pool: &PgPool,
    user_id: Uuid,
    req: UpdateProfileRequest,
) -> AppResult<UserProfileDto> {
    if let Some(ref tz_str) = req.timezone {
        if tz_str.parse::<Tz>().is_err() {
            return Err(AppError::unprocessable(
                "INVALID_TIMEZONE",
                "Timezone tidak valid (contoh: Asia/Jakarta)",
            ));
        }
    }
    let normalized_phone = match req.shop_phone {
        Some(ref p) => Some(normalize_optional_e164(Some(p))?),
        None => None,
    };

    let mut tx = pool.begin().await?;

    if let Some(ref name) = req.name {
        sqlx::query("UPDATE users SET name = $1, updated_at = NOW() WHERE id = $2")
            .bind(name.trim())
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(ref shop_name) = req.shop_name {
        sqlx::query("UPDATE shops SET name = $1, updated_at = NOW() WHERE user_id = $2")
            .bind(shop_name.trim())
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(phone_opt) = normalized_phone {
        sqlx::query("UPDATE shops SET phone = $1, updated_at = NOW() WHERE user_id = $2")
            .bind(phone_opt)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(ref address) = req.shop_address {
        let addr = if address.trim().is_empty() {
            None
        } else {
            Some(address.trim())
        };
        sqlx::query("UPDATE shops SET address = $1, updated_at = NOW() WHERE user_id = $2")
            .bind(addr)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(ref tz) = req.timezone {
        sqlx::query("UPDATE shops SET timezone = $1, updated_at = NOW() WHERE user_id = $2")
            .bind(tz.trim())
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }

    repository::write_audit_log(
        &mut *tx,
        user_id,
        "PROFILE_UPDATED",
        "user",
        Some(user_id),
        json!({}),
    )
    .await?;

    tx.commit().await?;
    get_profile(pool, user_id).await
}

pub async fn change_password(
    pool: &PgPool,
    user_id: Uuid,
    req: ChangePasswordRequest,
) -> AppResult<()> {
    validate_password_policy(&req.new_password)?;
    let user = repository::find_user_by_id(pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengguna tidak ditemukan"))?;

    if !verify_password(&req.current_password, &user.password_hash) {
        return Err(AppError::unauthorized("Password saat ini salah"));
    }

    let new_hash = hash_password(&req.new_password)?;
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE users SET password_hash = $1, updated_at = NOW() WHERE id = $2")
        .bind(new_hash)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    repository::revoke_all_user_refresh_tokens(&mut *tx, user_id).await?;
    repository::write_audit_log(
        &mut *tx,
        user_id,
        "PASSWORD_CHANGED",
        "user",
        Some(user_id),
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
