use crate::models::DashboardService;
pub use crate::models::ServiceWithStatus;
use crate::AppState;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use std::net::IpAddr;
use std::str::FromStr;
use uuid::Uuid;

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

#[derive(Debug)]
pub enum AppError {
    Internal(anyhow::Error),
    BadRequest(String),
    NotFound(String),
    Unauthorized(String),
    Forbidden(String),
    TooManyRequests(String),
    ServiceUnavailable(String),
    Conflict(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            AppError::Internal(err) => {
                tracing::error!("Internal error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An internal server error occurred.".to_string(),
                )
            }
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg),
            AppError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg),
            AppError::TooManyRequests(msg) => (StatusCode::TOO_MANY_REQUESTS, msg),
            AppError::ServiceUnavailable(msg) => (StatusCode::SERVICE_UNAVAILABLE, msg),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg),
        };
        (status, Json(ErrorResponse { error: msg })).into_response()
    }
}

pub fn map_sqlx_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(db_err) = &err {
        return match db_err.code().as_deref() {
            Some("23505") => AppError::Conflict("Resource already exists".into()),
            Some("23503") => AppError::Conflict(
                "Resource is referenced by other records or references a missing record".into(),
            ),
            Some("23514") | Some("22P02") | Some("P0001") => {
                AppError::BadRequest(db_err.message().to_string())
            }
            _ => AppError::Internal(err.into()),
        };
    }
    AppError::Internal(err.into())
}

impl<E: Into<anyhow::Error>> From<E> for AppError {
    fn from(err: E) -> Self {
        let anyhow_err = err.into();
        match anyhow_err.downcast::<sqlx::Error>() {
            Ok(sqlx_err) => map_sqlx_error(sqlx_err),
            Err(other) => AppError::Internal(other),
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;

pub fn parse_ip_addr(value: &str) -> AppResult<IpAddr> {
    IpAddr::from_str(value).map_err(|_| AppError::BadRequest("Invalid IP address".into()))
}

pub fn parse_ip_status_or_default(value: Option<&str>) -> crate::models::IpStatus {
    crate::models::IpStatus::parse_or_default(value)
}

pub async fn enrich_services_with_status(
    state: &AppState,
    services: Vec<DashboardService>,
) -> Vec<ServiceWithStatus> {
    if services.is_empty() {
        return Vec::new();
    }

    let service_ids: Vec<Uuid> = services.iter().map(|s| s.id).collect();
    let (mut history_map, stats_map) = state
        .db
        .get_services_health_history_and_stats(&service_ids)
        .await
        .unwrap_or_default();

    services
        .into_iter()
        .map(|s| {
            let history = history_map.remove(&s.id).unwrap_or_default();
            // Derive current status directly from most recent history check
            let status = history
                .last()
                .map(|h| h.status.clone())
                .unwrap_or_else(|| "UNKNOWN".to_string());

            // Derive 7-day uptime % directly from service_health_checks
            let uptime_percentage = if let Some(&(total, up)) = stats_map.get(&s.id) {
                if total > 0 {
                    (up as f64 / total as f64) * 100.0
                } else {
                    100.0
                }
            } else {
                100.0
            };

            ServiceWithStatus {
                service: s,
                status,
                uptime_percentage,
                history,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_error_maps_status_codes_and_json() {
        let bad = AppError::BadRequest("bad input".into()).into_response();
        assert_eq!(bad.status(), StatusCode::BAD_REQUEST);

        let conflict = AppError::Conflict("already exists".into()).into_response();
        assert_eq!(conflict.status(), StatusCode::CONFLICT);

        let not_found = AppError::NotFound("missing".into()).into_response();
        assert_eq!(not_found.status(), StatusCode::NOT_FOUND);

        let unauth = AppError::Unauthorized("no auth".into()).into_response();
        assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);
    }
}
