use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use sea_orm::DatabaseConnection;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::common::realtime::RealtimeHub;
use crate::config::AppConfig;

#[derive(Debug, Clone)]
pub struct ZaloPkceSession {
    pub code_verifier: String,
    pub tenant_id: Uuid,
    pub redirect_uri: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub config: Arc<AppConfig>,
    pub realtime: RealtimeHub,
    pub http_client: reqwest::Client,
    pub zalo_pkce_store: Arc<RwLock<HashMap<String, ZaloPkceSession>>>,
    pub zalo_domain_verifier: Arc<RwLock<Option<String>>>,
}

impl AppState {
    pub fn new(db: DatabaseConnection, config: AppConfig) -> Self {
        let initial_verifier = std::env::var("ZALO_DOMAIN_VERIFIER")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let http_client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .build()
            .expect("Failed to construct HTTP client");

        Self {
            db,
            config: Arc::new(config),
            realtime: RealtimeHub::new(),
            http_client,
            zalo_pkce_store: Arc::new(RwLock::new(HashMap::new())),
            zalo_domain_verifier: Arc::new(RwLock::new(initial_verifier)),
        }
    }
}
