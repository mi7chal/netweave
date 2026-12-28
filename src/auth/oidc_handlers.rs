use super::{AuthUser, OidcStatusResponse, Role, AUTH_SESSION_KEY};
use crate::handlers::common::{AppError, AppResult};
use crate::AppState;
use axum::{
    extract::{Query, State},
    response::{IntoResponse, Redirect},
    Json,
};
use std::str::FromStr;
use tower_sessions::Session;

const OIDC_NONCE_KEY: &str = "oidc_nonce";
const OIDC_CSRF_KEY: &str = "oidc_csrf";

/// Only allow first-login OIDC account linking when the IdP verified the email,
/// the account is not already linked, and the target account is not an admin.
pub(crate) fn can_auto_link_oidc_user(
    email_verified: bool,
    role: &str,
    existing_subject: Option<&str>,
) -> bool {
    email_verified && existing_subject.is_none() && !role.eq_ignore_ascii_case("ADMIN")
}

/// OIDC auth callback parameters.
#[derive(serde::Deserialize)]
pub struct AuthCallbackParams {
    code: String,
    state: String,
}

/// Checks if OIDC is enabled.
pub async fn check_oidc_handler(
    State(state): State<AppState>,
) -> AppResult<Json<OidcStatusResponse>> {
    let oidc_enabled = state.oidc.read().await.is_some();
    Ok(Json(OidcStatusResponse { oidc_enabled }))
}

/// OIDC login handler.
pub async fn oidc_login(State(state): State<AppState>, session: Session) -> AppResult<Redirect> {
    let oidc = state.oidc.read().await.clone();

    if let Some(oidc) = oidc {
        let (auth_url, csrf_token, nonce) = oidc.authorization_url();

        if let Err(error) = session.insert(OIDC_NONCE_KEY, nonce.secret().clone()).await {
            tracing::error!("Failed to store OIDC nonce in session: {}", error);
            return Err(AppError::Internal(error.into()));
        }

        if let Err(error) = session
            .insert(OIDC_CSRF_KEY, csrf_token.secret().clone())
            .await
        {
            tracing::error!("Failed to store OIDC CSRF in session: {}", error);
            return Err(AppError::Internal(error.into()));
        }

        Ok(Redirect::to(auth_url.as_str()))
    } else {
        Err(AppError::ServiceUnavailable(
            "OIDC authentication is not configured.".into(),
        ))
    }
}

/// OIDC callback endpoint.
pub async fn oidc_callback(
    State(state): State<AppState>,
    session: Session,
    Query(params): Query<AuthCallbackParams>,
) -> impl IntoResponse {
    let oidc = match state.oidc.read().await.clone() {
        Some(service) => service,
        None => {
            return (
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                "OIDC authentication is not configured.",
            )
                .into_response();
        }
    };

    let stored_csrf = session
        .get::<String>(OIDC_CSRF_KEY)
        .await
        .unwrap_or_else(|error| {
            tracing::warn!("Failed to read OIDC CSRF from session: {}", error);
            None
        });
    if stored_csrf.as_deref() != Some(&params.state) {
        return Redirect::to("/login?error=auth_failed").into_response();
    }

    let stored_nonce = session
        .get::<String>(OIDC_NONCE_KEY)
        .await
        .unwrap_or_else(|error| {
            tracing::warn!("Failed to read OIDC nonce from session: {}", error);
            None
        });
    let nonce = match stored_nonce {
        Some(nonce) => openidconnect::Nonce::new(nonce),
        None => return Redirect::to("/login?error=auth_failed").into_response(),
    };

    let (claims, _id_token) = match oidc.exchange_code(params.code, &nonce).await {
        Ok(result) => result,
        Err(error) => {
            tracing::error!("OIDC code exchange failed: {}", error);
            return Redirect::to("/login?error=auth_failed").into_response();
        }
    };

    let _ = session.remove::<String>(OIDC_NONCE_KEY).await;
    let _ = session.remove::<String>(OIDC_CSRF_KEY).await;

    let subject = claims.subject().as_str();
    let email_claim = claims.email().map(|value| value.to_string());
    let email_verified = claims.email_verified() == Some(true);
    let username = claims
        .preferred_username()
        .map(|value| value.to_string())
        .or_else(|| email_claim.clone())
        .unwrap_or_else(|| {
            let prefix: String = subject.chars().take(8).collect();
            format!("user_{}", prefix)
        });

    // Handle missing email claim safely without violating unique constraint
    let email = email_claim
        .clone()
        .unwrap_or_else(|| format!("{}@oidc.local", username));

    // 1. Match by auth_subject_id first
    let user = match state.db.get_user_by_auth_subject_id(subject).await {
        Ok(Some(creds)) => {
            if !creds.is_active {
                tracing::warn!("OIDC login rejected for inactive user '{}'", creds.username);
                return Redirect::to("/login?error=auth_failed").into_response();
            }
            AuthUser {
                id: creds.id,
                username: creds.username,
                role: Role::from_str(&creds.role).unwrap_or(Role::Viewer),
            }
        }
        Ok(None) => {
            // 2. Only consider auto-linking when the IdP explicitly verified the email.
            // Never auto-link by preferred_username or onto ADMIN accounts.
            let linked_candidate = if email_verified {
                if let Some(ref verified_email) = email_claim {
                    match state.db.get_user_by_email(verified_email).await {
                        Ok(user) => user,
                        Err(error) => {
                            tracing::error!(
                                "Database error checking email during OIDC callback: {}",
                                error
                            );
                            return Redirect::to("/login?error=auth_failed").into_response();
                        }
                    }
                } else {
                    None
                }
            } else {
                None
            };

            if let Some(creds) = linked_candidate {
                if !creds.is_active {
                    tracing::warn!("OIDC login rejected for inactive user '{}'", creds.username);
                    return Redirect::to("/login?error=auth_failed").into_response();
                }
                if !can_auto_link_oidc_user(
                    email_verified,
                    &creds.role,
                    creds.auth_subject_id.as_deref(),
                ) {
                    tracing::warn!(
                        "OIDC auto-link refused for user '{}' (role={}, already_linked={})",
                        creds.username,
                        creds.role,
                        creds.auth_subject_id.is_some()
                    );
                    return Redirect::to("/login?error=auth_failed").into_response();
                }
                if let Err(e) = state.db.link_auth_subject_id(creds.id, subject).await {
                    tracing::warn!(
                        "Failed to link auth_subject_id for '{}': {}",
                        creds.username,
                        e
                    );
                    return Redirect::to("/login?error=auth_failed").into_response();
                }
                AuthUser {
                    id: creds.id,
                    username: creds.username,
                    role: Role::from_str(&creds.role).unwrap_or(Role::Viewer),
                }
            } else {
                // 3. User not linked — check oidc_auto_import setting
                let auto_import = state
                    .db
                    .get_setting("oidc_auto_import")
                    .await
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| "false".to_string());

                if auto_import != "true" {
                    tracing::warn!(
                        "OIDC auto-import is disabled. Rejecting login for unlinked user '{}'",
                        username
                    );
                    return Redirect::to("/login?error=auth_failed").into_response();
                }

                let role = Role::Viewer;
                let id = match state
                    .db
                    .create_user_with_subject(&username, &email, Some(subject), None, role.as_str())
                    .await
                {
                    Ok(id) => {
                        tracing::info!("Created new OIDC user '{}' (Viewer)", username);
                        id
                    }
                    Err(error) => {
                        tracing::error!(
                            "Failed to auto-create OIDC user '{}': {}",
                            username,
                            error
                        );
                        return Redirect::to("/login?error=auth_failed").into_response();
                    }
                };
                AuthUser { id, username, role }
            }
        }
        Err(error) => {
            tracing::error!(
                "Database error during OIDC callback subject lookup: {}",
                error
            );
            return Redirect::to("/login?error=auth_failed").into_response();
        }
    };

    if let Err(error) = session.cycle_id().await {
        tracing::warn!("Failed to cycle session ID during OIDC callback: {}", error);
    }

    if let Err(error) = session.insert(AUTH_SESSION_KEY, &user).await {
        tracing::error!("Failed to set session during OIDC callback: {}", error);
        return Redirect::to("/login?error=auth_failed").into_response();
    }

    Redirect::to("/").into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_link_allows_verified_unlinked_viewer() {
        assert!(can_auto_link_oidc_user(true, "VIEWER", None));
        assert!(can_auto_link_oidc_user(true, "viewer", None));
    }

    #[test]
    fn auto_link_rejects_unverified_admin_or_already_linked() {
        assert!(!can_auto_link_oidc_user(false, "VIEWER", None));
        assert!(!can_auto_link_oidc_user(true, "ADMIN", None));
        assert!(!can_auto_link_oidc_user(true, "admin", None));
        assert!(!can_auto_link_oidc_user(true, "VIEWER", Some("sub-123")));
    }
}
