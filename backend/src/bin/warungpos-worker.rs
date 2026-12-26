use std::sync::Arc;
use tokio::sync::watch;

use warungpos::{
    config::AppConfig,
    infrastructure::{
        database::{create_pool, run_migrations},
        logging::init_logging,
    },
    jobs::scheduler::run_scheduler,
    modules::whatsapp::provider::RoutingWhatsAppProvider,
};

#[tokio::main]
async fn main() {
    init_logging();

    let config = AppConfig::from_env().unwrap_or_else(|e| {
        tracing::error!("Configuration error: {}", e);
        std::process::exit(1);
    });

    let pool = create_pool(&config.database_url).await.unwrap_or_else(|e| {
        tracing::error!("Database connection failed: {}", e);
        std::process::exit(1);
    });

    run_migrations(&pool).await.unwrap_or_else(|e| {
        tracing::error!("Database migration failed: {}", e);
        std::process::exit(1);
    });

    let provider = Arc::new(RoutingWhatsAppProvider::new(
        config.fonnte_api_base_url.clone(),
        config.whatsapp_api_base_url.clone(),
        config.whatsapp_api_version.clone(),
    ));

    let (tx, rx) = watch::channel(false);
    tokio::spawn(async move {
        let ctrl_c = async {
            let _ = tokio::signal::ctrl_c().await;
        };
        #[cfg(unix)]
        let terminate = async {
            if let Ok(mut sig) =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            {
                sig.recv().await;
            }
        };
        #[cfg(not(unix))]
        let terminate = std::future::pending::<()>();

        tokio::select! {
            _ = ctrl_c => {},
            _ = terminate => {},
        }
        let _ = tx.send(true);
    });

    tracing::info!("warungpos-worker started");
    run_scheduler(pool, config, provider, rx).await;
}
