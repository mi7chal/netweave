use crate::models::Integration;
use crate::AppState;
use anyhow::Result;
use chrono::Utc;
use tokio::time::{sleep, Duration};

pub mod adguard;
mod lease_actions;
pub mod proxmox;
pub use lease_actions::{trigger_static_lease_delete, trigger_static_lease_push};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntegrationType {
    AdGuardHome,
    ProxmoxVE,
}

#[derive(Debug, Clone)]
pub struct IntegrationDhcpLease {
    pub hostname: String,
    pub mac_address: String,
    pub ip_address: String,
    pub is_static: bool,
}

#[derive(Debug, Clone)]
pub struct IntegrationNetwork {
    pub name: String,
    pub cidr: String,
    pub gateway: Option<String>,
    pub vlan_id: Option<i32>,
}

#[derive(Debug, Clone)]
pub struct IntegrationDeviceInterface {
    pub name: String,
    pub mac_address: Option<String>,
    pub ip_addresses: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct IntegrationDevice {
    pub name: String,
    pub vmid: Option<i64>,
    pub node: Option<String>,
    pub status: String,
    pub device_type: crate::models::DeviceType,
    pub cpu_cores: Option<i32>,
    pub ram_gb: Option<i32>,
    pub storage_gb: Option<i32>,
    pub os_info: Option<String>,
    pub interfaces: Vec<IntegrationDeviceInterface>,
}

#[async_trait::async_trait]
pub trait IntegrationProvider: Send + Sync {
    fn provider_id(&self) -> &str;
    fn integration_type(&self) -> IntegrationType;
    async fn health_check(&self) -> Result<()>;
    async fn fetch_services(&self) -> Result<Vec<crate::models::CreateServicePayload>> {
        Ok(Vec::new())
    }
    async fn fetch_dhcp_status(
        &self,
    ) -> Result<(Vec<IntegrationNetwork>, Vec<IntegrationDhcpLease>)> {
        Ok((Vec::new(), Vec::new()))
    }
    async fn fetch_devices(&self) -> Result<Vec<IntegrationDevice>> {
        Ok(Vec::new())
    }
    async fn push_static_lease(&self, mac: &str, ip: &str, hostname: &str) -> Result<()>;
    async fn delete_static_lease(&self, mac: &str, ip: &str, hostname: &str) -> Result<()>;
}

// ---------------------------------------------------------------------------
// Background sync task
// ---------------------------------------------------------------------------

pub async fn run_sync_task(state: AppState) {
    tracing::info!("Starting integration sync task...");
    loop {
        if let Err(e) = sync_all_integrations(&state).await {
            tracing::error!("Integration sync cycle failed: {}", e);
        }
        sleep(Duration::from_secs(1800)).await;
    }
}

pub async fn sync_single_integration(state: &AppState, model: &Integration) {
    {
        let mut active = state.syncing_integrations.lock().await;
        if !active.insert(model.id) {
            tracing::debug!(
                "Skipping overlapping sync for integration '{}' ({})",
                model.name,
                model.id
            );
            return;
        }
    }

    set_integration_status(state, model, "SYNCING").await;

    match process_integration(state, model).await {
        Ok(_) => {
            if let Err(e) = state
                .db
                .update_integration_status(model.id, "ACTIVE", Some(Utc::now()))
                .await
            {
                tracing::error!("Failed to update integration status: {}", e);
            }
        }
        Err(e) => {
            tracing::error!("Failed to sync integration {}: {}", model.name, e);
            let err_msg: String = format!("ERROR: {}", friendly_integration_error_message(&e))
                .chars()
                .take(50)
                .collect();
            set_integration_status(state, model, &err_msg).await;
        }
    }

    state.syncing_integrations.lock().await.remove(&model.id);
    state
        .events_tx
        .send("{\"type\":\"sync_completed\"}".to_string())
        .ok();
}

async fn sync_all_integrations(state: &AppState) -> Result<()> {
    let all = state.db.list_integrations().await?;
    for model in all {
        sync_single_integration(state, &model).await;
    }
    Ok(())
}

fn friendly_integration_error_message(error: &anyhow::Error) -> String {
    let lower = error.to_string().to_lowercase();

    if lower.contains("timed out") || lower.contains("timeout") {
        return "request timed out".to_string();
    }
    if lower.contains("unauthorized") || lower.contains("401") {
        return "authentication failed (check integration credentials)".to_string();
    }
    if lower.contains("forbidden") || lower.contains("403") {
        return "access denied by provider".to_string();
    }
    if lower.contains("connection refused") {
        return "cannot connect to provider endpoint".to_string();
    }
    if lower.contains("dns") || lower.contains("name or service not known") {
        return "provider host could not be resolved".to_string();
    }
    if lower.contains("certificate") || lower.contains("tls") {
        return "tls/certificate validation failed".to_string();
    }

    error.to_string()
}

// ---------------------------------------------------------------------------
// Provider factory
// ---------------------------------------------------------------------------

pub fn create_provider(model: &Integration) -> Result<Box<dyn IntegrationProvider>> {
    match model.provider_type.as_str() {
        "AdGuardHome" => Ok(Box::new(adguard::AdGuardIntegration::new(&model.config)?)),
        "ProxmoxVE" | "proxmox" => Ok(Box::new(proxmox::ProxmoxIntegration::new(&model.config)?)),
        other => Err(anyhow::anyhow!("Unknown provider type: {}", other)),
    }
}

// ---------------------------------------------------------------------------
// Integration processing (Delegates DB operations to state.db.sync_*)
// ---------------------------------------------------------------------------

pub async fn process_integration(state: &AppState, model: &Integration) -> Result<()> {
    let provider = create_provider(model)?;

    let (networks, devices) = provider.fetch_dhcp_status().await?;
    state.db.sync_networks(networks, &model.name).await?;
    state.db.sync_devices(devices).await?;

    let imported_devices = provider.fetch_devices().await?;
    if !imported_devices.is_empty() {
        state
            .db
            .sync_imported_devices(imported_devices, &model.name)
            .await?;
    }

    Ok(())
}

async fn set_integration_status(state: &AppState, model: &Integration, status: &str) {
    if let Err(e) = state
        .db
        .update_integration_status(model.id, status, None)
        .await
    {
        tracing::warn!("Failed to set integration status to '{}': {}", status, e);
    }
}
