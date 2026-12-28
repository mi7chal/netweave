use crate::auth::Role;
use crate::handlers::common::{AppError, AppResult};
use crate::models::{CreateUserPayload, UpdateUserPayload, User};
use crate::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use std::str::FromStr;
use uuid::Uuid;

fn role_or_bad_request(role: &str) -> AppResult<Role> {
    Role::from_str(role).map_err(|e| AppError::BadRequest(e.to_string()))
}

fn map_user_error(err: anyhow::Error) -> AppError {
    let msg = err.to_string();
    if msg.contains("Username already exists") {
        AppError::Conflict("Username already exists".into())
    } else if msg.contains("Email already exists") {
        AppError::Conflict("Email already exists".into())
    } else {
        AppError::Internal(err)
    }
}

pub async fn list_users(State(state): State<AppState>) -> AppResult<Json<Vec<User>>> {
    let users = state.db.list_users().await?;
    Ok(Json(users))
}

pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<User>> {
    let user = state
        .db
        .get_user(id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    Ok(Json(user))
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserPayload>,
) -> AppResult<Json<Uuid>> {
    let role = role_or_bad_request(&payload.role)?;

    let password_hash = if let Some(pwd) = payload.password {
        let hash = tokio::task::spawn_blocking(move || bcrypt::hash(pwd, bcrypt::DEFAULT_COST))
            .await
            .map_err(|e| AppError::Internal(e.into()))?
            .map_err(|e| AppError::Internal(e.into()))?;
        Some(hash)
    } else {
        None
    };

    let new_id = state
        .db
        .create_user(
            &payload.username,
            &payload.email,
            password_hash.as_deref(),
            role.as_str(),
            payload.is_active,
        )
        .await
        .map_err(map_user_error)?;

    Ok(Json(new_id))
}

pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUserPayload>,
) -> AppResult<Json<bool>> {
    let existing_user = state
        .db
        .get_user(id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    let next_role = match payload.role.as_deref() {
        Some(role) => role_or_bad_request(role)?,
        None => role_or_bad_request(&existing_user.role)?,
    };
    let next_is_active = payload.is_active.unwrap_or(existing_user.is_active);

    // Keep at least one active admin in the system.
    if existing_user.role == Role::Admin.as_str()
        && existing_user.is_active
        && (!next_role.is_admin() || !next_is_active)
    {
        let admins = state.db.active_admin_count().await?;
        if admins <= 1 {
            return Err(AppError::Forbidden(
                "Cannot deactivate or demote the last active admin user".into(),
            ));
        }
    }

    let password_hash = if let Some(pwd) = payload.password.clone() {
        if !pwd.is_empty() {
            let hash = tokio::task::spawn_blocking(move || bcrypt::hash(pwd, bcrypt::DEFAULT_COST))
                .await
                .map_err(|e| AppError::Internal(e.into()))?
                .map_err(|e| AppError::Internal(e.into()))?;
            Some(hash)
        } else {
            None
        }
    } else {
        None
    };

    let updated = state
        .db
        .update_user(id, payload, password_hash)
        .await
        .map_err(map_user_error)?;

    if !updated {
        return Err(AppError::NotFound("User not found".into()));
    }

    Ok(Json(true))
}

pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let existing_user = state
        .db
        .get_user(id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    // Keep at least one active admin in the system.
    if existing_user.role == Role::Admin.as_str() && existing_user.is_active {
        let admins = state.db.active_admin_count().await?;
        if admins <= 1 {
            return Err(AppError::Forbidden(
                "Cannot delete the last active admin user".into(),
            ));
        }
    }

    let deleted = state.db.delete_user(id).await?;
    if !deleted {
        return Err(AppError::NotFound("User not found".into()));
    }

    Ok(StatusCode::NO_CONTENT)
}
