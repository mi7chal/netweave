mod api;
mod cors;
mod middleware;
mod spa;

use crate::auth;
use crate::AppState;
use axum::Router;
use tower_sessions::{ExpiredDeletion, Expiry, SessionManagerLayer};
use tower_sessions_sqlx_store::PostgresStore;

use api::{auth_protected_api_routes, dashboard_routes, public_api_routes};
use cors::build_cors_layer;

/// Creates main app router.
pub async fn create_router(state: AppState) -> anyhow::Result<Router> {
    let session_store = PostgresStore::new(state.db.pool.clone());
    session_store
        .migrate()
        .await
        .map_err(|error| anyhow::anyhow!("Failed to migrate session store: {}", error))?;

    let cleanup_store = session_store.clone();
    tokio::spawn(async move {
        if let Err(e) = cleanup_store
            .continuously_delete_expired(tokio::time::Duration::from_secs(3600))
            .await
        {
            tracing::warn!("Session cleanup task exited: {}", e);
        }
    });

    use sha2::Digest;
    let key_bytes = sha2::Sha512::digest(state.config.session_secret.as_bytes());
    let key = tower_sessions::cookie::Key::from(&key_bytes[..]);

    let session_layer = SessionManagerLayer::new(session_store)
        .with_signed(key)
        .with_secure(state.config.session_secure_cookie)
        .with_http_only(true)
        .with_same_site(tower_sessions::cookie::SameSite::Lax)
        .with_expiry(Expiry::OnInactivity(
            tower_sessions::cookie::time::Duration::hours(1),
        ));

    let auth_routes = auth::routes(state.clone());

    Ok(Router::new()
        .nest("/api", dashboard_routes(state.clone()))
        .nest("/api", auth_protected_api_routes(state.clone()))
        .nest("/api", public_api_routes())
        .nest("/api/auth", auth_routes)
        .fallback(spa::spa_handler)
        .layer(build_cors_layer(&state.config.allowed_origins))
        .layer(session_layer)
        .with_state(state))
}

#[cfg(test)]
mod tests {
    use sha2::Digest;

    #[test]
    fn test_session_key_derivation_handles_all_secret_lengths() {
        for secret in [
            "",
            "short",
            "12345678",
            "medium-length-secret-under-64-bytes",
            "a-very-long-secret-key-that-exceeds-sixty-four-bytes-in-length-and-contains-many-characters",
        ] {
            let key_bytes = sha2::Sha512::digest(secret.as_bytes());
            assert_eq!(key_bytes.len(), 64);
            let key = tower_sessions::cookie::Key::from(&key_bytes[..]);
            // Verification that key is initialized without panic
            let _ = key.signing();
        }
    }
}
