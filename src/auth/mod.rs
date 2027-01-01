//! # Authentication module
//!
//! Manages authentication using server-side sessions (tower-sessions) and,
//! optionally, OIDC for login.

use crate::db::Db;
use crate::handlers::common::{AppError, AppResult};
use crate::AppState;
use axum::{
    extract::{ConnectInfo, Extension, State},
    routing::get,
    Json, Router,
};
use bcrypt::DEFAULT_COST;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::str::FromStr;
use tower_sessions::Session;
use uuid::Uuid;

pub mod oidc;
mod oidc_handlers;

pub const AUTH_SESSION_KEY: &str = "auth_user";

/// User role enum
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    strum::Display,
    strum::EnumString,
    strum::AsRefStr,
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    Admin,
    Viewer,
}

impl Role {
    pub fn is_admin(&self) -> bool {
        matches!(self, Role::Admin)
    }

    pub fn as_str(&self) -> &str {
        self.as_ref()
    }
}

/// Ensures that default admin user exists if one was configured using ENV variables.
/// Should be used only on startup. It won't override existing user data.
pub async fn ensure_default_users(db: &Db) {
    if let (Ok(username), Ok(password)) = (
        std::env::var("DEFAULT_ADMIN_USER"),
        std::env::var("DEFAULT_ADMIN_PASSWORD"),
    ) {
        if let Ok(Some(_)) = db.get_user_by_username(&username).await {
            tracing::debug!("Default admin user already exists: {}", username);
            return;
        }

        let hashed = match tokio::task::spawn_blocking(move || {
            bcrypt::hash(&password, DEFAULT_COST)
        })
        .await
        {
            Ok(Ok(h)) => h,
            Ok(Err(e)) => {
                tracing::error!("Failed to hash default admin password: {}", e);
                return;
            }
            Err(e) => {
                tracing::error!("Task join error for password hash: {}", e);
                return;
            }
        };

        let default_email = format!("{username}@homelab.local");
        match db
            .create_user(&username, &default_email, Some(&hashed), "ADMIN", true)
            .await
        {
            Ok(_) => tracing::info!("Default admin user created: {}", username),
            Err(e) => tracing::error!("Failed to ensure default admin user: {}", e),
        }
    }
}

/// Authenticated user info
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AuthUser {
    pub id: Uuid,
    pub username: String,
    pub role: Role,
}

/// Response for `/api/auth/me` without altering the session payload shape.
#[derive(Serialize)]
pub struct MeResponse {
    #[serde(flatten)]
    pub user: AuthUser,
    pub oidc_linked: bool,
}

/// Login DTO
#[derive(Deserialize)]
pub struct LoginPayload {
    pub username: String,
    pub password: String,
}

/// Auth response
#[derive(Serialize)]
pub struct AuthStatusResponse {
    pub status: &'static str,
    pub message: &'static str,
}

/// Logout response DTO
#[derive(Serialize)]
pub struct LogoutResponse {
    pub status: &'static str,
}

/// OIDC status response DTO
#[derive(Serialize)]
pub struct OidcStatusResponse {
    pub oidc_enabled: bool,
}

/// Change password DTO
#[derive(Deserialize)]
pub struct ChangePasswordPayload {
    pub current_password: Option<String>,
    pub new_password: String,
}

/// Main login handler
pub async fn login_username_password(
    State(state): State<AppState>,
    connect_info: Option<Extension<ConnectInfo<SocketAddr>>>,
    session: Session,
    Json(payload): Json<LoginPayload>,
) -> AppResult<Json<AuthStatusResponse>> {
    let client_ip = connect_info
        .map(|Extension(ConnectInfo(addr))| addr.ip())
        .unwrap_or_else(|| std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));

    // Rate limiter keyed by (client_ip, username)
    if !state
        .login_rate_limiter
        .check(client_ip, &payload.username)
        .await
    {
        return Err(AppError::TooManyRequests(
            "Too many login attempts. Please try again later.".into(),
        ));
    }

    match state.db.get_user_by_username(&payload.username).await {
        Ok(Some(creds)) => {
            if !creds.is_active {
                return Err(AppError::Unauthorized(
                    "Invalid username or password".into(),
                ));
            }

            // OIDC-only user without a password will have an empty or null password_hash
            let Some(password_hash) = creds.password_hash.filter(|h| !h.is_empty()) else {
                return Err(AppError::Unauthorized(
                    "Invalid username or password".into(),
                ));
            };

            let password = payload.password;
            let is_valid = tokio::task::spawn_blocking(move || {
                bcrypt::verify(&password, &password_hash).unwrap_or(false)
            })
            .await
            .unwrap_or(false);

            if is_valid {
                let auth_user = AuthUser {
                    id: creds.id,
                    username: creds.username,
                    role: Role::from_str(&creds.role).unwrap_or(Role::Viewer),
                };

                if let Err(e) = session.cycle_id().await {
                    tracing::warn!("Failed to cycle session ID during login: {}", e);
                }

                if let Err(e) = session.insert(AUTH_SESSION_KEY, &auth_user).await {
                    tracing::error!("Failed to set session during login: {}", e);
                    return Err(AppError::Internal(e.into()));
                }

                return Ok(Json(AuthStatusResponse {
                    status: "success",
                    message: "Logged in successfully",
                }));
            }
        }
        Ok(None) => {}
        Err(e) => {
            tracing::error!("Login DB error: {}", e);
            return Err(AppError::Internal(e));
        }
    }

    Err(AppError::Unauthorized(
        "Invalid username or password".into(),
    ))
}

/// Returns self user data verified against current database state.
pub async fn me_handler(
    State(state): State<AppState>,
    session: Session,
) -> AppResult<Json<MeResponse>> {
    let user = session
        .get::<AuthUser>(AUTH_SESSION_KEY)
        .await
        .unwrap_or_else(|e| {
            tracing::warn!("Failed to read auth session: {}", e);
            None
        });

    let Some(session_user) = user else {
        return Err(AppError::Unauthorized("Not authenticated".into()));
    };

    match state.db.get_user_by_id(session_user.id).await? {
        Some(creds) if creds.is_active => Ok(Json(MeResponse {
            user: AuthUser {
                id: creds.id,
                username: creds.username,
                role: Role::from_str(&creds.role).unwrap_or(Role::Viewer),
            },
            oidc_linked: creds.auth_subject_id.is_some(),
        })),
        _ => {
            let _ = session.flush().await;
            Err(AppError::Unauthorized("Not authenticated".into()))
        }
    }
}

/// Handles user self password change
pub async fn change_password_handler(
    State(state): State<AppState>,
    session: Session,
    Json(payload): Json<ChangePasswordPayload>,
) -> AppResult<Json<AuthStatusResponse>> {
    if payload.new_password.trim().is_empty() {
        return Err(AppError::BadRequest("New password cannot be empty".into()));
    }

    let auth_user = session
        .get::<AuthUser>(AUTH_SESSION_KEY)
        .await
        .ok()
        .flatten()
        .ok_or(AppError::Unauthorized("Not authenticated".into()))?;

    let user = state
        .db
        .get_user_by_id(auth_user.id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    if !user.is_active {
        return Err(AppError::Forbidden("User is disabled".into()));
    }

    // Require current password only when an existing local password is set.
    // OIDC user can change password without having set one.
    if let Some(existing_hash) = user.password_hash.filter(|h| !h.is_empty()) {
        let Some(current_password) = payload.current_password else {
            return Err(AppError::BadRequest("Current password is required".into()));
        };
        let is_valid = tokio::task::spawn_blocking(move || {
            bcrypt::verify(&current_password, &existing_hash).unwrap_or(false)
        })
        .await
        .unwrap_or(false);

        if !is_valid {
            return Err(AppError::Unauthorized(
                "Current password is incorrect".into(),
            ));
        }
    }

    let new_password = payload.new_password;
    let new_hash = tokio::task::spawn_blocking(move || bcrypt::hash(&new_password, DEFAULT_COST))
        .await
        .map_err(|e| AppError::Internal(e.into()))?
        .map_err(|e| AppError::Internal(e.into()))?;

    let updated = state
        .db
        .update_user_password_hash(auth_user.id, &new_hash)
        .await?;

    if !updated {
        return Err(AppError::NotFound("User not found".into()));
    }

    Ok(Json(AuthStatusResponse {
        status: "success",
        message: "Password changed successfully",
    }))
}

pub async fn logout_handler(session: Session) -> AppResult<Json<LogoutResponse>> {
    if let Err(e) = session.flush().await {
        tracing::warn!("Failed to flush session on logout: {}", e);
    }
    Ok(Json(LogoutResponse { status: "success" }))
}

pub fn routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/me", get(me_handler))
        .route("/check-oidc", get(oidc_handlers::check_oidc_handler))
        .route(
            "/login",
            get(oidc_handlers::oidc_login).post(login_username_password),
        )
        .route("/link", get(oidc_handlers::oidc_link))
        .route(
            "/change-password",
            axum::routing::post(change_password_handler),
        )
        .route("/callback", get(oidc_handlers::oidc_callback))
        .route("/logout", axum::routing::post(logout_handler))
        .with_state(state)
}
