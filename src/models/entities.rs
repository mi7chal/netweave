use super::types::{DeviceType, IpStatus};
use chrono::{DateTime, Utc};
use ipnetwork::IpNetwork;
use mac_address::MacAddress;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::net::IpAddr;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub auth_subject_id: Option<String>,
    pub role: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Network {
    pub id: Uuid,
    pub name: String,
    pub cidr: IpNetwork,
    pub vlan_id: Option<i32>,
    pub gateway: Option<IpAddr>,
    pub dns_servers: Option<Vec<IpAddr>>,
    pub description: Option<String>,
    #[serde(default)]
    pub assigned_ip_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Device {
    pub id: Uuid,
    pub parent_device_id: Option<Uuid>,
    pub hostname: String,
    #[sqlx(rename = "type")]
    pub device_type: DeviceType,
    pub cpu_cores: Option<i16>,
    pub ram_gb: Option<f32>,
    pub storage_gb: Option<f32>,
    pub os_info: Option<String>,
    pub meta_data: Option<Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Interface {
    pub id: Uuid,
    pub device_id: Uuid,
    pub name: String,
    pub mac_address: Option<MacAddress>,
    #[sqlx(rename = "type")]
    pub interface_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct IpAddress {
    pub id: Uuid,
    pub network_id: Uuid,
    pub interface_id: Option<Uuid>,
    pub ip_address: IpAddr,
    pub mac_address: Option<MacAddress>,
    pub status: IpStatus,
    pub description: Option<String>,
    pub is_static: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Service {
    pub id: Uuid,
    pub device_id: Option<Uuid>,
    pub name: String,
    pub base_url: String,
    pub health_endpoint: Option<String>,
    pub monitor_interval_seconds: Option<i32>,
    pub total_checks: Option<i32>,
    pub successful_checks: Option<i32>,
    pub is_public: Option<bool>,
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Integration {
    pub id: Uuid,
    pub name: String,
    pub provider_type: String,
    pub config: Value,
    pub last_sync_at: Option<DateTime<Utc>>,
    pub status: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DashboardService {
    pub id: Uuid,
    pub name: String,
    pub base_url: String,
    pub health_endpoint: Option<String>,
    pub is_public: bool,
    pub total_checks: i32,
    pub successful_checks: i32,
    pub device_hostname: String,
    pub device_id: Option<Uuid>,
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceCheckHistory {
    pub timestamp: DateTime<Utc>,
    pub status: String,
}

/// Dashboard/service list item with live status and uptime (unifies dashboard and services handlers).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceWithStatus {
    #[serde(flatten)]
    pub service: DashboardService,
    pub status: String,
    pub uptime_percentage: f64,
    pub history: Vec<ServiceCheckHistory>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceIpView {
    pub id: Uuid, // Interface ID
    pub device_id: Uuid,
    pub interface_name: String,
    pub ip_address: IpAddr,
    pub mac_address: Option<MacAddress>,
    pub is_static: Option<bool>,
    pub status: Option<IpStatus>,
    pub network_name: Option<String>,
    pub network_cidr: Option<IpNetwork>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkIpView {
    pub id: Uuid, // IpAddress ID
    pub ip_address: IpAddr,
    pub device_id: Option<Uuid>,
    pub device_hostname: Option<String>,
    pub interface_name: Option<String>,
    pub mac_address: Option<MacAddress>,
    pub status: IpStatus,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceListView {
    pub id: Uuid,
    pub parent_device_id: Option<Uuid>,
    pub hostname: String,
    pub device_type: DeviceType,
    pub cpu_cores: Option<i32>,
    pub ram_gb: Option<i32>,
    pub storage_gb: Option<i32>,
    pub os_info: Option<String>,
    pub created_at: DateTime<Utc>,
    // Flattened fields for list view
    pub primary_ip: Option<IpAddr>,
    pub mac_address: Option<MacAddress>,
    pub is_static: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceDetails {
    #[serde(flatten)]
    pub device: Device,
    pub interfaces: Vec<InterfaceWithIps>,
    pub services: Vec<ServiceWithStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfaceWithIps {
    #[serde(flatten)]
    pub interface: Interface,
    pub ips: Vec<IpAddress>,
}
