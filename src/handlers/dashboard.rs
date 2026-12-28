use crate::auth::AuthUser;
use crate::handlers::common::{enrich_services_with_status, AppResult, ServiceWithStatus};
use crate::AppState;
use axum::{
    extract::{Extension, State},
    Json,
};
use serde::Serialize;

#[derive(Serialize)]
pub struct DashboardData {
    pub services: Vec<ServiceWithStatus>,
}

pub async fn show_dashboard(
    State(state): State<AppState>,
    user: Option<Extension<AuthUser>>,
) -> AppResult<Json<DashboardData>> {
    let mut services = state.db.list_dashboard_services().await?;
    if user.is_none() {
        services.retain(|s| s.is_public);
    }
    let services = enrich_services_with_status(&state, services).await;
    Ok(Json(DashboardData { services }))
}
