use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    config::AppConfig,
    middleware::rate_limit::{build_limiter, KeyedLimiter},
    modules::whatsapp::provider::{RoutingWhatsAppProvider, WhatsAppProvider},
};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
    pub whatsapp_provider: Arc<dyn WhatsAppProvider>,
    pub auth_limiter: KeyedLimiter,
    pub sensitive_limiter: KeyedLimiter,
}

impl AppState {
    pub fn new(pool: PgPool, config: AppConfig) -> Self {
        let provider: Arc<dyn WhatsAppProvider> = Arc::new(RoutingWhatsAppProvider::new(
            config.fonnte_api_base_url.clone(),
            config.whatsapp_api_base_url.clone(),
            config.whatsapp_api_version.clone(),
        ));
        Self::with_provider(pool, config, provider)
    }

    pub fn with_provider(
        pool: PgPool,
        config: AppConfig,
        whatsapp_provider: Arc<dyn WhatsAppProvider>,
    ) -> Self {
        let auth_limiter = build_limiter(config.rate_limit_auth_per_minute);
        let sensitive_limiter = build_limiter(config.rate_limit_sensitive_per_minute);
        Self {
            pool,
            config,
            whatsapp_provider,
            auth_limiter,
            sensitive_limiter,
        }
    }
}
