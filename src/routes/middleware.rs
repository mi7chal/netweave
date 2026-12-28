use crate::auth::{AuthUser, Role, AUTH_SESSION_KEY};
use crate::AppState;
use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::str::FromStr;
use tower_sessions::Session;

/// Authentication middleware backed by server-side sessions (tower-sessions).
/// The authenticated [`AuthUser`] is loaded from session storage, its `is_active`
/// status is verified against the DB, and its role is refreshed.
pub(super) async fn auth_middleware(
    State(state): State<AppState>,
    session: Session,
    mut request: Request,
    next: Next,
) -> Response {
    let Ok(Some(mut user)) = session.get::<AuthUser>(AUTH_SESSION_KEY).await else {
        return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
    };

    // Verify user is_active and refresh role from DB
    match state.db.get_user_by_id(user.id).await {
        Ok(Some(creds)) if creds.is_active => {
            if let Ok(role) = Role::from_str(&creds.role) {
                user.role = role;
            }
        }
        _ => {
            // User deactivated, deleted, or DB error
            let _ = session.flush().await;
            return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
        }
    }

    request.extensions_mut().insert(user);
    next.run(request).await
}

/// Additional auth middleware for pages that may or may not require authentication. When
/// `homepage_public` setting is enabled this middleware skips authentication.
pub(super) async fn optional_auth_middleware(
    State(state): State<AppState>,
    session: Session,
    mut request: Request,
    next: Next,
) -> Response {
    if let Ok(Some(mut user)) = session.get::<AuthUser>(AUTH_SESSION_KEY).await {
        if let Ok(Some(creds)) = state.db.get_user_by_id(user.id).await {
            if creds.is_active {
                if let Ok(role) = Role::from_str(&creds.role) {
                    user.role = role;
                }
                request.extensions_mut().insert(user);
                return next.run(request).await;
            }
        }
    }

    let homepage_public = state
        .db
        .get_setting("homepage_public")
        .await
        .ok()
        .flatten()
        .map(|value| value == "true")
        .unwrap_or(false);

    if homepage_public {
        return next.run(request).await;
    }

    (StatusCode::UNAUTHORIZED, "Unauthorized").into_response()
}

/// Admin access check.
pub(super) async fn require_admin(request: Request, next: Next) -> Response {
    let is_admin = request
        .extensions()
        .get::<AuthUser>()
        .map(|user| user.role.is_admin())
        .unwrap_or(false);

    if is_admin {
        return next.run(request).await;
    }

    (StatusCode::FORBIDDEN, "Forbidden: Admin access required").into_response()
}
