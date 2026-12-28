pub mod auth;
pub mod config;
pub mod db;
pub mod handlers;
pub mod integrations;
pub mod models;
pub mod monitoring;
pub mod routes;
pub mod utils;
pub mod validation;

use crate::auth::oidc::OidcService;
use crate::config::Config;
use crate::db::Db;
use crate::utils::rate_limit::LoginRateLimiter;
use axum::Router;
use sqlx::postgres::PgPool;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, RwLock};
use uuid::Uuid;

pub use crate::monitoring::ServiceStatus;

/// General app state object. It contains all app data used during runtime (mutable and not).
#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub config: Config,
    pub oidc: Arc<RwLock<Option<OidcService>>>,
    pub login_rate_limiter: LoginRateLimiter,
    pub events_tx: tokio::sync::broadcast::Sender<String>,
    pub syncing_integrations: Arc<Mutex<HashSet<Uuid>>>,
}

/// State builder
pub async fn create_state(
    config: Config,
    pool: PgPool,
    oidc: Option<OidcService>,
) -> anyhow::Result<AppState> {
    let db = Db::new(pool);
    let login_rate_limiter = LoginRateLimiter::new(10, Duration::from_secs(60));
    let (events_tx, _) = tokio::sync::broadcast::channel(256);
    // Runs migrations, it allows seamless version updates or database creation.
    sqlx::migrate!("./migrations")
        .run(&db.pool)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to run migrations: {}", e))?;

    auth::ensure_default_users(&db).await;

    Ok(AppState {
        db,
        config,
        oidc: Arc::new(RwLock::new(oidc)),
        login_rate_limiter,
        events_tx,
        syncing_integrations: Arc::new(Mutex::new(HashSet::new())),
    })
}

// Builds app router
pub async fn create_app(state: AppState) -> anyhow::Result<Router> {
    routes::create_router(state).await
}
