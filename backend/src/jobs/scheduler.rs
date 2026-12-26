use std::sync::Arc;
use std::time::Duration;

use sqlx::PgPool;
use tokio::sync::watch;

use crate::{
    config::AppConfig,
    jobs::{
        message_worker::process_outbox_events,
        reminder_worker::{process_due_reminders, recover_stuck_jobs},
    },
    modules::whatsapp::provider::WhatsAppProvider,
};

pub async fn run_scheduler(
    pool: PgPool,
    config: AppConfig,
    provider: Arc<dyn WhatsAppProvider>,
    mut shutdown: watch::Receiver<bool>,
) {
    let poll_interval = Duration::from_secs(config.worker_poll_interval_secs.max(1));
    tracing::info!(
        poll_interval_secs = poll_interval.as_secs(),
        stuck_timeout_secs = config.worker_stuck_timeout_secs,
        "WarungPOS worker scheduler started"
    );

    loop {
        if let Err(err) = recover_stuck_jobs(&pool, config.worker_stuck_timeout_secs).await {
            tracing::error!(error = %err, "recover_stuck_jobs failed");
        }
        if let Err(err) = process_due_reminders(&pool, &config, provider.as_ref(), 10).await {
            tracing::error!(error = %err, "process_due_reminders failed");
        }
        if let Err(err) = process_outbox_events(&pool, &config, provider.as_ref(), 10).await {
            tracing::error!(error = %err, "process_outbox_events failed");
        }

        tokio::select! {
            _ = tokio::time::sleep(poll_interval) => {}
            _ = shutdown.changed() => {
                if *shutdown.borrow() {
                    tracing::info!("WarungPOS worker scheduler shutting down gracefully");
                    break;
                }
            }
        }
    }
}
