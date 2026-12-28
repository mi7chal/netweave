use crate::handlers::common::{AppError, AppResult};
use crate::models::Integration;
use crate::utils::encryption;
use crate::validation;
use crate::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Deserialize, Serialize, Clone)]
pub struct CreateIntegrationPayload {
    pub name: String,
    pub provider_type: String,
    pub config: serde_json::Value,
}

fn token_id_embeds_secret(val: &str) -> bool {
    val.starts_with("PVEAPIToken=") || val.contains('=')
}

pub(crate) fn validate_and_prepare_integration_config(config: &Value) -> AppResult<Value> {
    let mut config_to_save = config.clone();
    if let Value::Object(ref mut map) = config_to_save {
        if let Some(token_id) = map.get("token_id").and_then(|v| v.as_str()) {
            if token_id_embeds_secret(token_id) {
                return Err(AppError::BadRequest(
                    "Provide token_id and token_secret in their separate fields rather than embedding a secret in token_id".into(),
                ));
            }
        }
        for field in ["password", "token", "token_secret", "secret"] {
            if let Some(val) = map
                .get(field)
                .and_then(|v| v.as_str())
                .filter(|v| !v.is_empty())
            {
                let encrypted = encryption::encrypt(val)
                    .map_err(|e| AppError::Internal(anyhow::anyhow!("Encryption error: {e}")))?;
                map.insert(field.to_string(), serde_json::json!(encrypted));
            }
        }
    }
    Ok(config_to_save)
}

pub fn sanitize_integration(mut integration: Integration) -> Integration {
    if let Value::Object(ref mut map) = integration.config {
        map.remove("password");
        map.remove("token");
        map.remove("token_secret");
        map.remove("secret");
        if map
            .get("token_id")
            .and_then(|v| v.as_str())
            .is_some_and(token_id_embeds_secret)
        {
            map.remove("token_id");
        }
    }
    integration
}

pub async fn list_integrations(State(state): State<AppState>) -> AppResult<Json<Vec<Integration>>> {
    let list = state.db.list_integrations().await?;
    Ok(Json(list.into_iter().map(sanitize_integration).collect()))
}

pub async fn create_integration(
    State(state): State<AppState>,
    Json(payload): Json<CreateIntegrationPayload>,
) -> AppResult<Json<Integration>> {
    validation::validate_name(&payload.name, "Integration name", 100)
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let config_to_save = validate_and_prepare_integration_config(&payload.config)?;

    let saved = state
        .db
        .create_integration(
            Uuid::now_v7(),
            &payload.name,
            &payload.provider_type,
            config_to_save,
        )
        .await?;

    spawn_sync(state, saved.clone());
    Ok(Json(sanitize_integration(saved)))
}

pub async fn delete_integration(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    state.db.delete_integration(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn trigger_sync(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let integration = match state.db.get_integration(id).await {
        Ok(Some(i)) => i,
        Ok(None) => return (StatusCode::NOT_FOUND, "Integration not found").into_response(),
        Err(e) => return AppError::Internal(e).into_response(),
    };

    let _ = state
        .db
        .update_integration_status(integration.id, "SYNCING", None)
        .await;
    spawn_sync(state, integration);
    (StatusCode::ACCEPTED, "Sync started").into_response()
}

pub fn spawn_sync(state: AppState, integration: Integration) {
    tokio::spawn(async move {
        crate::integrations::sync_single_integration(&state, &integration).await;
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use serde_json::json;

    #[test]
    fn rejects_secret_embedded_in_token_id() {
        let cfg =
            json!({ "url": "https://pve.local:8006", "token_id": "PVEAPIToken=root@pam!t=secret" });
        assert!(matches!(
            validate_and_prepare_integration_config(&cfg),
            Err(AppError::BadRequest(_))
        ));

        let cfg_eq = json!({ "url": "https://pve.local:8006", "token_id": "root@pam!t=secret" });
        assert!(matches!(
            validate_and_prepare_integration_config(&cfg_eq),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn sanitize_strips_secrets_and_legacy_token_id() {
        let now = Utc::now();
        let integration = Integration {
            id: Uuid::now_v7(),
            name: "pve".into(),
            provider_type: "ProxmoxVE".into(),
            config: json!({
                "url": "https://pve.local:8006",
                "token_id": "PVEAPIToken=root@pam!t=secret",
                "token_secret": "enc",
                "password": "pw",
                "token": "tok",
                "secret": "sec",
                "allow_self_signed": true
            }),
            last_sync_at: None,
            status: Some("ACTIVE".into()),
            created_at: now,
            updated_at: now,
        };
        let sanitized = sanitize_integration(integration);
        let obj = sanitized.config.as_object().unwrap();
        assert!(!obj.contains_key("token_id"));
        assert!(!obj.contains_key("token_secret"));
        assert!(!obj.contains_key("password"));
        assert!(!obj.contains_key("token"));
        assert!(!obj.contains_key("secret"));
        assert_eq!(obj.get("allow_self_signed"), Some(&json!(true)));
    }
}
