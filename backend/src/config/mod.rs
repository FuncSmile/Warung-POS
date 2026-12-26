use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_env: String,
    pub app_host: String,
    pub app_port: u16,
    pub database_url: String,
    pub jwt_access_secret: String,
    pub jwt_refresh_secret: String,
    pub jwt_access_ttl_secs: i64,
    pub jwt_refresh_ttl_secs: i64,
    pub token_encryption_key: String,
    pub whatsapp_default_provider: String,
    pub fonnte_api_base_url: String,
    pub fonnte_webhook_token: String,
    pub whatsapp_api_version: String,
    pub whatsapp_api_base_url: String,
    pub whatsapp_verify_token: String,
    pub whatsapp_app_secret: String,
    pub upload_dir: String,
    pub max_upload_bytes: usize,
    pub releases_dir: String,
    pub mobile_latest_version: String,
    pub mobile_latest_build_number: i32,
    pub mobile_min_supported_build_number: i32,
    pub mobile_force_update: bool,
    pub mobile_apk_download_url: String,
    pub mobile_release_notes: String,
    pub run_embedded_worker: bool,
    pub worker_poll_interval_secs: u64,
    pub worker_stuck_timeout_secs: i64,
    pub cors_allowed_origins: String,
    pub rate_limit_auth_per_minute: u32,
    pub rate_limit_sensitive_per_minute: u32,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let _ = dotenvy::dotenv();

        let app_env = env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());
        let is_prod = app_env.eq_ignore_ascii_case("production");

        let database_url =
            env::var("DATABASE_URL").map_err(|_| "DATABASE_URL wajib dikonfigurasi".to_string())?;

        let jwt_access_secret = env::var("JWT_ACCESS_SECRET").unwrap_or_else(|_| {
            if is_prod {
                String::new()
            } else {
                "warungpos_dev_access_secret_key_change_in_prod_32b".to_string()
            }
        });
        let jwt_refresh_secret = env::var("JWT_REFRESH_SECRET").unwrap_or_else(|_| {
            if is_prod {
                String::new()
            } else {
                "warungpos_dev_refresh_secret_key_change_in_prod_32b".to_string()
            }
        });
        let token_encryption_key = env::var("TOKEN_ENCRYPTION_KEY").unwrap_or_else(|_| {
            if is_prod {
                String::new()
            } else {
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string()
            }
        });

        if is_prod {
            if jwt_access_secret.len() < 32 {
                return Err("JWT_ACCESS_SECRET minimal 32 karakter di production".to_string());
            }
            if jwt_refresh_secret.len() < 32 {
                return Err("JWT_REFRESH_SECRET minimal 32 karakter di production".to_string());
            }
            if token_encryption_key.len() < 32 {
                return Err("TOKEN_ENCRYPTION_KEY minimal 32 karakter di production".to_string());
            }
        }

        let app_port = env::var("APP_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .map_err(|_| "APP_PORT tidak valid".to_string())?;

        let jwt_access_ttl_secs = env::var("JWT_ACCESS_TTL_SECS")
            .unwrap_or_else(|_| "900".to_string())
            .parse::<i64>()
            .unwrap_or(900);

        let jwt_refresh_ttl_secs = env::var("JWT_REFRESH_TTL_SECS")
            .unwrap_or_else(|_| "2592000".to_string())
            .parse::<i64>()
            .unwrap_or(2_592_000);

        let max_upload_bytes = env::var("MAX_UPLOAD_BYTES")
            .unwrap_or_else(|_| "5242880".to_string())
            .parse::<usize>()
            .unwrap_or(5 * 1024 * 1024);

        let run_embedded_worker = env::var("RUN_EMBEDDED_WORKER")
            .map(|v| !matches!(v.trim().to_lowercase().as_str(), "false" | "0" | "no"))
            .unwrap_or(true);

        let worker_poll_interval_secs = env::var("WORKER_POLL_INTERVAL_SECS")
            .unwrap_or_else(|_| "5".to_string())
            .parse::<u64>()
            .unwrap_or(5);

        let worker_stuck_timeout_secs = env::var("WORKER_STUCK_TIMEOUT_SECS")
            .unwrap_or_else(|_| "300".to_string())
            .parse::<i64>()
            .unwrap_or(300);

        let rate_limit_auth_per_minute = env::var("RATE_LIMIT_AUTH_PER_MINUTE")
            .unwrap_or_else(|_| "30".to_string())
            .parse::<u32>()
            .unwrap_or(30)
            .max(1);

        let rate_limit_sensitive_per_minute = env::var("RATE_LIMIT_SENSITIVE_PER_MINUTE")
            .unwrap_or_else(|_| "20".to_string())
            .parse::<u32>()
            .unwrap_or(20)
            .max(1);

        Ok(Self {
            app_env,
            app_host: env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            app_port,
            database_url,
            jwt_access_secret,
            jwt_refresh_secret,
            jwt_access_ttl_secs,
            jwt_refresh_ttl_secs,
            token_encryption_key,
            whatsapp_default_provider: env::var("WHATSAPP_PROVIDER")
                .unwrap_or_else(|_| "FONNTE".to_string())
                .trim()
                .to_uppercase(),
            fonnte_api_base_url: env::var("FONNTE_API_BASE_URL")
                .unwrap_or_else(|_| "https://api.fonnte.com".to_string()),
            fonnte_webhook_token: env::var("FONNTE_WEBHOOK_TOKEN")
                .unwrap_or_else(|_| "dev_fonnte_webhook_token".to_string()),
            whatsapp_api_version: env::var("WHATSAPP_API_VERSION")
                .unwrap_or_else(|_| "v22.0".to_string()),
            whatsapp_api_base_url: env::var("WHATSAPP_API_BASE_URL")
                .unwrap_or_else(|_| "https://graph.facebook.com".to_string()),
            whatsapp_verify_token: env::var("WHATSAPP_VERIFY_TOKEN")
                .unwrap_or_else(|_| "dev_verify_token".to_string()),
            whatsapp_app_secret: env::var("WHATSAPP_APP_SECRET")
                .unwrap_or_else(|_| "dev_app_secret".to_string()),
            upload_dir: env::var("UPLOAD_DIR").unwrap_or_else(|_| "./uploads".to_string()),
            max_upload_bytes,
            releases_dir: env::var("RELEASES_DIR").unwrap_or_else(|_| "./releases".to_string()),
            mobile_latest_version: env::var("MOBILE_LATEST_VERSION")
                .unwrap_or_else(|_| "1.0.0".to_string()),
            mobile_latest_build_number: env::var("MOBILE_LATEST_BUILD_NUMBER")
                .unwrap_or_else(|_| "1".to_string())
                .parse::<i32>()
                .unwrap_or(1)
                .max(1),
            mobile_min_supported_build_number: env::var("MOBILE_MIN_SUPPORTED_BUILD_NUMBER")
                .unwrap_or_else(|_| "1".to_string())
                .parse::<i32>()
                .unwrap_or(1)
                .max(1),
            mobile_force_update: env::var("MOBILE_FORCE_UPDATE")
                .map(|v| matches!(v.trim().to_lowercase().as_str(), "true" | "1" | "yes"))
                .unwrap_or(false),
            mobile_apk_download_url: env::var("MOBILE_APK_DOWNLOAD_URL")
                .unwrap_or_default()
                .trim()
                .to_string(),
            mobile_release_notes: env::var("MOBILE_RELEASE_NOTES")
                .unwrap_or_default()
                .trim()
                .to_string(),
            run_embedded_worker,
            worker_poll_interval_secs,
            worker_stuck_timeout_secs,
            cors_allowed_origins: env::var("CORS_ALLOWED_ORIGINS")
                .unwrap_or_else(|_| "*".to_string()),
            rate_limit_auth_per_minute,
            rate_limit_sensitive_per_minute,
        })
    }

    pub fn for_test(database_url: String) -> Self {
        Self {
            app_env: "test".to_string(),
            app_host: "127.0.0.1".to_string(),
            app_port: 0,
            database_url,
            jwt_access_secret: "test_access_secret_key_for_warungpos_integration_tests_32b"
                .to_string(),
            jwt_refresh_secret: "test_refresh_secret_key_for_warungpos_integration_tests_32b"
                .to_string(),
            jwt_access_ttl_secs: 900,
            jwt_refresh_ttl_secs: 86_400,
            token_encryption_key:
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string(),
            whatsapp_default_provider: "FONNTE".to_string(),
            fonnte_api_base_url: "https://api.fonnte.com".to_string(),
            fonnte_webhook_token: "test_fonnte_webhook_token".to_string(),
            whatsapp_api_version: "v22.0".to_string(),
            whatsapp_api_base_url: "https://graph.facebook.com".to_string(),
            whatsapp_verify_token: "test_verify_token".to_string(),
            whatsapp_app_secret: "test_app_secret".to_string(),
            upload_dir: "./target/test_uploads".to_string(),
            max_upload_bytes: 5 * 1024 * 1024,
            releases_dir: "./target/test_releases".to_string(),
            mobile_latest_version: "1.2.0".to_string(),
            mobile_latest_build_number: 3,
            mobile_min_supported_build_number: 2,
            mobile_force_update: false,
            mobile_apk_download_url: "https://example.com/warungpos-v1.2.0.apk".to_string(),
            mobile_release_notes: "Perbaikan dan fitur baru".to_string(),
            run_embedded_worker: false,
            worker_poll_interval_secs: 1,
            worker_stuck_timeout_secs: 60,
            cors_allowed_origins: "*".to_string(),
            rate_limit_auth_per_minute: 1000,
            rate_limit_sensitive_per_minute: 1000,
        }
    }
}
