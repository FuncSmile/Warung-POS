use std::net::SocketAddr;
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
    routes::build_router,
    state::AppState,
};

#[tokio::main]
async fn main() {
    init_logging();

    let config = AppConfig::from_env().unwrap_or_else(|e| {
        tracing::error!("Configuration error: {}", e);
        std::process::exit(1);
    });

    if let Err(e) = tokio::fs::create_dir_all(&config.upload_dir).await {
        tracing::warn!(error = %e, "Could not create upload directory");
    }
    if let Err(e) = tokio::fs::create_dir_all(&config.releases_dir).await {
        tracing::warn!(error = %e, "Could not create releases directory");
    }

    let pool = create_pool(&config.database_url).await.unwrap_or_else(|e| {
        tracing::error!("Database connection failed: {}", e);
        std::process::exit(1);
    });

    run_migrations(&pool).await.unwrap_or_else(|e| {
        tracing::error!("Database migration failed: {}", e);
        std::process::exit(1);
    });

    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let worker_handle = if config.run_embedded_worker {
        let provider = Arc::new(RoutingWhatsAppProvider::new(
            config.fonnte_api_base_url.clone(),
            config.whatsapp_api_base_url.clone(),
            config.whatsapp_api_version.clone(),
        ));
        tracing::info!(
            poll_interval_secs = config.worker_poll_interval_secs,
            "Starting embedded background worker in warungpos-api"
        );
        Some(tokio::spawn(run_scheduler(
            pool.clone(),
            config.clone(),
            provider,
            shutdown_rx,
        )))
    } else {
        tracing::info!("Embedded background worker disabled (RUN_EMBEDDED_WORKER=false)");
        None
    };

    let addr: SocketAddr = format!("{}:{}", config.app_host, config.app_port)
        .parse()
        .expect("Invalid APP_HOST:APP_PORT");

    let state = AppState::new(pool, config);
    let app = build_router(state);

    tracing::info!("warungpos-api listening on http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        shutdown_signal().await;
        let _ = shutdown_tx.send(true);
    })
    .await
    .expect("Server error");

    if let Some(handle) = worker_handle {
        let _ = handle.await;
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("Shutdown signal received");
}
