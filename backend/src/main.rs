use std::net::SocketAddr;
use std::time::Duration;

use sea_orm::SqlxPostgresConnector;
use sqlx::postgres::PgPoolOptions;
use tokio::sync::watch;
use tracing_subscriber::EnvFilter;

use primera_loyalty_be::config::AppConfig;
use primera_loyalty_be::router::build_router;
use primera_loyalty_be::seed::seed_if_empty;
use primera_loyalty_be::services::reward_service::expire_overdue_redemptions;
use primera_loyalty_be::services::workflow_service::wake_due_delayed_workflows;
use primera_loyalty_be::state::AppState;

async fn shutdown_signal(shutdown_tx: watch::Sender<bool>) {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("Shutdown signal received, stopping background workers and HTTP server...");
    let _ = shutdown_tx.send(true);
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,primera_loyalty_be=debug,sqlx=warn")),
        )
        .init();

    let config = AppConfig::from_env().expect("Failed to load application config");
    let pool = PgPoolOptions::new()
        .max_connections(15)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    tracing::info!("Running PostgreSQL migrations...");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run SQLx migrations");

    let db = SqlxPostgresConnector::from_sqlx_postgres_pool(pool);

    if let Err(err) = seed_if_empty(&db).await {
        panic!("Failed to seed initial demo tenants: {err}");
    }

    let state = AppState::new(db, config.clone());
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);

    // Background worker: release expired RESERVED redemptions every 30 seconds
    let worker_db = state.db.clone();
    let worker_hub = state.realtime.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(30));
        loop {
            tokio::select! {
                _ = interval.tick() => {
                    match expire_overdue_redemptions(&worker_db, &worker_hub).await {
                        Ok(n) if n > 0 => {
                            tracing::info!(released = n, "Auto-expired overdue redemptions");
                        }
                        Err(err) => {
                            tracing::warn!(error = %err, "Failed to expire overdue redemptions");
                        }
                        _ => {}
                    }
                    if let Err(err) = wake_due_delayed_workflows(&worker_db, &worker_hub).await {
                        tracing::warn!(error = %err, "Failed to wake delayed workflows");
                    }
                }
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        tracing::info!("Redemption expiry worker exited cleanly");
                        break;
                    }
                }
            }
        }
    });

    let app = build_router(state);
    let addr: SocketAddr = format!("{}:{}", config.app_host, config.app_port)
        .parse()
        .expect("Invalid bind address");

    tracing::info!(%addr, "Primera Loyalty Rust Backend listening");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal(shutdown_tx))
        .await
        .expect("Axum server exited unexpectedly");
}
