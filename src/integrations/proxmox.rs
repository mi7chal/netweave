use crate::integrations::{
    IntegrationDevice, IntegrationDeviceInterface, IntegrationDhcpLease, IntegrationNetwork,
    IntegrationProvider, IntegrationType,
};
use crate::models::{CreateServicePayload, DeviceType};
use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::Value;
use std::time::Duration;

pub struct ProxmoxIntegration {
    url: String,
    token_id: String,
    token_secret: String,
    client: Client,
}

impl ProxmoxIntegration {
    pub fn new(config: &Value) -> Result<Self> {
        let mut url = config
            .get("url")
            .and_then(|v| v.as_str())
            .context("Missing URL")?
            .trim_end_matches('/')
            .to_string();

        if !url.starts_with("http://") && !url.starts_with("https://") {
            url = format!("https://{}", url);
        }

        let token_secret_raw = config
            .get("token_secret")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        let token_secret = decrypt_field_if_needed(token_secret_raw);

        let token_id_val = config
            .get("token_id")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        let user_val = config.get("user").and_then(|v| v.as_str()).unwrap_or("");

        let auth_header = build_auth_header(token_id_val, user_val, &token_secret)?;

        let skip_tls_verify = config
            .get("allow_self_signed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::AUTHORIZATION,
            reqwest::header::HeaderValue::from_str(&auth_header)
                .context("Invalid Proxmox authorization header")?,
        );

        let client = Client::builder()
            .timeout(Duration::from_secs(15))
            .danger_accept_invalid_certs(skip_tls_verify)
            .default_headers(headers)
            .build()?;

        Ok(Self {
            url,
            token_id: token_id_val.to_string(),
            token_secret,
            client,
        })
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn token_id(&self) -> &str {
        &self.token_id
    }

    pub fn token_secret(&self) -> &str {
        &self.token_secret
    }

    async fn fetch_node_workloads(&self, node: &str, is_lxc: bool) -> Vec<IntegrationDevice> {
        let kind_path = if is_lxc { "lxc" } else { "qemu" };
        let url = format!("{}/api2/json/nodes/{}/{}", self.url, node, kind_path);
        let res = match self.client.get(&url).send().await {
            Ok(res) if res.status().is_success() => res,
            Ok(res) => {
                tracing::warn!(
                    "Failed to fetch {} for node {}: {}",
                    kind_path,
                    node,
                    res.status()
                );
                return Vec::new();
            }
            Err(e) => {
                tracing::warn!("Error fetching {} for node {}: {}", kind_path, node, e);
                return Vec::new();
            }
        };

        let json: Value = res.json().await.unwrap_or(Value::Null);
        let summaries = if is_lxc {
            parse_lxcs_response(&json)
        } else {
            parse_vms_response(&json)
        };

        let mut devices = Vec::with_capacity(summaries.len());
        for item in summaries {
            let mut interfaces = Vec::new();
            let cfg_url = format!(
                "{}/api2/json/nodes/{}/{}/{}/config",
                self.url, node, kind_path, item.vmid
            );
            if let Ok(cfg_res) = self.client.get(&cfg_url).send().await {
                if cfg_res.status().is_success() {
                    let cfg_json: Value = cfg_res.json().await.unwrap_or(Value::Null);
                    interfaces = parse_config_interfaces(&cfg_json, is_lxc);
                }
            }

            if item.status == "running" {
                let iface_url = if is_lxc {
                    format!(
                        "{}/api2/json/nodes/{}/lxc/{}/interfaces",
                        self.url, node, item.vmid
                    )
                } else {
                    format!(
                        "{}/api2/json/nodes/{}/qemu/{}/agent/network-get-interfaces",
                        self.url, node, item.vmid
                    )
                };
                if let Ok(ifaces_res) = self.client.get(&iface_url).send().await {
                    if ifaces_res.status().is_success() {
                        let ifaces_json: Value = ifaces_res.json().await.unwrap_or(Value::Null);
                        let dynamic_ifaces = if is_lxc {
                            parse_lxc_interfaces(&ifaces_json)
                        } else {
                            parse_qemu_agent_interfaces(&ifaces_json)
                        };
                        merge_interfaces(&mut interfaces, dynamic_ifaces);
                    }
                }
            }

            devices.push(IntegrationDevice {
                name: item.name,
                vmid: Some(item.vmid),
                node: Some(node.to_string()),
                status: item.status,
                device_type: item.device_type,
                cpu_cores: item.cpu_cores,
                ram_gb: item.ram_gb,
                storage_gb: item.storage_gb,
                os_info: Some("Proxmox VE".to_string()),
                interfaces,
            });
        }

        devices
    }

    pub async fn fetch_all_devices(&self) -> Result<Vec<IntegrationDevice>> {
        let nodes_url = format!("{}/api2/json/nodes", self.url);
        let res = self.client.get(&nodes_url).send().await?;
        if !res.status().is_success() {
            let status = res.status();
            let body = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "Failed to fetch Proxmox nodes: {} - {}",
                status,
                body
            ));
        }

        let nodes_json: Value = res.json().await.unwrap_or(Value::Null);
        let nodes = parse_nodes_response(&nodes_json);

        let mut all_devices = Vec::new();
        for node in &nodes {
            all_devices.extend(self.fetch_node_workloads(node, false).await);
            all_devices.extend(self.fetch_node_workloads(node, true).await);
        }

        Ok(all_devices)
    }
}

pub use crate::utils::encryption::decrypt_or_plain as decrypt_field_if_needed;

pub fn build_auth_header(token_id: &str, user: &str, token_secret: &str) -> Result<String> {
    if token_id.starts_with("PVEAPIToken=") {
        return Ok(token_id.to_string());
    }

    if token_secret.is_empty() {
        return Err(anyhow::anyhow!("Missing Proxmox token secret / password"));
    }

    let token_part = if token_id.contains('!') {
        token_id.to_string()
    } else if !user.is_empty() && !token_id.is_empty() {
        format!("{}!{}", user, token_id)
    } else if user.contains('!') {
        user.to_string()
    } else if !token_id.is_empty() {
        token_id.to_string()
    } else if !user.is_empty() {
        user.to_string()
    } else {
        return Err(anyhow::anyhow!("Missing Proxmox token_id or user"));
    };

    Ok(format!("PVEAPIToken={}={}", token_part, token_secret))
}

#[derive(serde::Deserialize)]
struct ProxmoxNodeItem {
    node: Option<String>,
    #[serde(default = "default_online_status")]
    status: String,
}

fn default_online_status() -> String {
    "online".to_string()
}

pub fn parse_nodes_response(json: &Value) -> Vec<String> {
    #[derive(serde::Deserialize)]
    struct NodesData {
        data: Option<Vec<ProxmoxNodeItem>>,
    }

    serde_json::from_value::<NodesData>(json.clone())
        .ok()
        .and_then(|d| d.data)
        .unwrap_or_default()
        .into_iter()
        .filter(|n| n.status != "offline")
        .filter_map(|n| n.node)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxmoxDeviceSummary {
    pub vmid: i64,
    pub name: String,
    pub status: String,
    pub cpu_cores: Option<i32>,
    pub ram_gb: Option<i32>,
    pub storage_gb: Option<i32>,
    pub device_type: DeviceType,
}

pub fn bytes_to_gb(val: &Value) -> Option<i32> {
    let bytes = val
        .as_u64()
        .or_else(|| val.as_i64().filter(|&n| n > 0).map(|n| n as u64))
        .or_else(|| val.as_f64().filter(|&f| f > 0.0).map(|f| f as u64))
        .or_else(|| val.as_str().and_then(|s| s.parse::<u64>().ok()))?;

    if bytes == 0 {
        return None;
    }

    const BYTES_IN_GB: u64 = 1024 * 1024 * 1024;
    Some((bytes / BYTES_IN_GB) as i32)
}

pub fn json_to_cpu_cores(val: &Value) -> Option<i32> {
    val.as_i64()
        .filter(|&n| n > 0)
        .map(|n| n as i32)
        .or_else(|| val.as_f64().filter(|&f| f > 0.0).map(|f| f.round() as i32))
        .or_else(|| {
            val.as_str()
                .and_then(|s| s.parse::<i32>().ok())
                .filter(|&c| c > 0)
        })
}

#[derive(serde::Deserialize)]
struct RawDeviceSummaryItem {
    #[serde(default, deserialize_with = "deserialize_flexible_vmid")]
    vmid: Option<i64>,
    name: Option<String>,
    hostname: Option<String>,
    #[serde(default = "default_unknown_status")]
    status: String,
    cpus: Option<Value>,
    maxmem: Option<Value>,
    maxdisk: Option<Value>,
}

fn default_unknown_status() -> String {
    "unknown".to_string()
}

fn deserialize_flexible_vmid<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt: Option<Value> = serde::Deserialize::deserialize(deserializer)?;
    match opt {
        Some(Value::Number(n)) => Ok(n.as_i64()),
        Some(Value::String(s)) => Ok(s.parse().ok()),
        _ => Ok(None),
    }
}

fn parse_device_summaries(json: &Value, kind: DeviceType) -> Vec<ProxmoxDeviceSummary> {
    #[derive(serde::Deserialize)]
    struct SummariesEnvelope {
        data: Option<Vec<RawDeviceSummaryItem>>,
    }

    let items = serde_json::from_value::<SummariesEnvelope>(json.clone())
        .ok()
        .and_then(|e| e.data)
        .unwrap_or_default();

    let default_prefix = if kind == DeviceType::Lxc { "lxc" } else { "vm" };

    items
        .into_iter()
        .filter_map(|item| {
            let vmid = item.vmid?;
            let name = item
                .name
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    if kind == DeviceType::Lxc {
                        item.hostname.filter(|s| !s.is_empty())
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| format!("{}-{}", default_prefix, vmid));

            Some(ProxmoxDeviceSummary {
                vmid,
                name,
                status: item.status,
                cpu_cores: item.cpus.as_ref().and_then(json_to_cpu_cores),
                ram_gb: item.maxmem.as_ref().and_then(bytes_to_gb),
                storage_gb: item.maxdisk.as_ref().and_then(bytes_to_gb),
                device_type: kind,
            })
        })
        .collect()
}

pub fn parse_vms_response(json: &Value) -> Vec<ProxmoxDeviceSummary> {
    parse_device_summaries(json, DeviceType::Vm)
}

pub fn parse_lxcs_response(json: &Value) -> Vec<ProxmoxDeviceSummary> {
    parse_device_summaries(json, DeviceType::Lxc)
}

pub fn extract_mac_from_string(s: &str) -> Option<String> {
    for part in s.split(',') {
        let part = part.trim();
        let val = if let Some((_, v)) = part.split_once('=') {
            v.trim()
        } else {
            part
        };
        if let Ok(mac) = val.parse::<mac_address::MacAddress>() {
            return Some(mac.to_string());
        }
    }
    None
}

pub fn extract_ip_from_string(s: &str) -> Option<String> {
    for part in s.split(',') {
        let part = part.trim();
        if let Some((k, v)) = part.split_once('=') {
            let k = k.trim().to_lowercase();
            let v = v.trim();
            if k == "ip" || k == "inet" {
                let ip_str = v.split('/').next().unwrap_or("").trim();
                if let Ok(std::net::IpAddr::V4(ipv4)) = ip_str.parse::<std::net::IpAddr>() {
                    if !ipv4.is_loopback() && !ipv4.is_unspecified() {
                        return Some(ipv4.to_string());
                    }
                }
            }
        }
    }
    None
}

fn parse_config_interfaces(json: &Value, is_lxc: bool) -> Vec<IntegrationDeviceInterface> {
    let mut interfaces = Vec::new();
    let Some(data) = json.get("data").and_then(|d| d.as_object()) else {
        return interfaces;
    };

    for i in 0..32 {
        let net_key = format!("net{i}");
        let Some(net_val) = data.get(&net_key).and_then(|v| v.as_str()) else {
            continue;
        };

        let iface_name = if is_lxc {
            net_val
                .split(',')
                .find_map(|p| {
                    let (k, v) = p.trim().split_once('=')?;
                    (k.trim().eq_ignore_ascii_case("name") && !v.trim().is_empty())
                        .then(|| v.trim().to_string())
                })
                .unwrap_or_else(|| net_key.clone())
        } else {
            net_key
        };

        let mac = extract_mac_from_string(net_val);
        let mut ips = Vec::new();

        if is_lxc {
            if let Some(ip) = extract_ip_from_string(net_val) {
                ips.push(ip);
            }
        } else {
            let ipconfig_key = format!("ipconfig{i}");
            if let Some(ipconfig_val) = data.get(&ipconfig_key).and_then(|v| v.as_str()) {
                if let Some(ip) = extract_ip_from_string(ipconfig_val) {
                    ips.push(ip);
                }
            }
        }

        interfaces.push(IntegrationDeviceInterface {
            name: iface_name,
            mac_address: mac,
            ip_addresses: ips,
        });
    }

    interfaces
}

pub fn parse_qemu_config(json: &Value) -> Vec<IntegrationDeviceInterface> {
    parse_config_interfaces(json, false)
}

pub fn parse_lxc_config(json: &Value) -> Vec<IntegrationDeviceInterface> {
    parse_config_interfaces(json, true)
}

#[derive(serde::Deserialize)]
struct QemuAgentEnvelope {
    data: Option<QemuAgentResultPayload>,
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum QemuAgentResultPayload {
    Wrapped { result: Vec<QemuAgentIfaceItem> },
    Direct(Vec<QemuAgentIfaceItem>),
}

#[derive(serde::Deserialize)]
struct QemuAgentIfaceItem {
    #[serde(default)]
    name: String,
    #[serde(rename = "hardware-address")]
    hardware_address: Option<String>,
    #[serde(rename = "ip-addresses", default)]
    ip_addresses: Vec<QemuAgentIpItem>,
}

#[derive(serde::Deserialize)]
struct QemuAgentIpItem {
    #[serde(rename = "ip-address")]
    ip_address: Option<String>,
}

pub fn parse_qemu_agent_interfaces(json: &Value) -> Vec<IntegrationDeviceInterface> {
    let envelope: Result<QemuAgentEnvelope, _> = serde_json::from_value(json.clone());
    let items = match envelope.ok().and_then(|e| e.data) {
        Some(QemuAgentResultPayload::Wrapped { result }) => result,
        Some(QemuAgentResultPayload::Direct(result)) => result,
        None => return Vec::new(),
    };

    items
        .into_iter()
        .filter_map(|iface| {
            let name = iface.name.trim();
            if name.is_empty() || name == "lo" || name.starts_with("lo:") {
                return None;
            }

            let mac = iface
                .hardware_address
                .filter(|m| !m.is_empty() && m != "00:00:00:00:00:00")
                .and_then(|m| m.parse::<mac_address::MacAddress>().ok())
                .map(|m| m.to_string());

            let ips = iface
                .ip_addresses
                .into_iter()
                .filter_map(|ip_entry| ip_entry.ip_address)
                .filter_map(|ip_str| ip_str.parse::<std::net::IpAddr>().ok())
                .filter_map(|ip| match ip {
                    std::net::IpAddr::V4(v4) if !v4.is_loopback() && !v4.is_unspecified() => {
                        Some(v4.to_string())
                    }
                    _ => None,
                })
                .collect();

            Some(IntegrationDeviceInterface {
                name: name.to_string(),
                mac_address: mac,
                ip_addresses: ips,
            })
        })
        .collect()
}

#[derive(serde::Deserialize)]
struct LxcInterfaceEnvelope {
    data: Option<Vec<LxcInterfaceItem>>,
}

#[derive(serde::Deserialize)]
struct LxcInterfaceItem {
    #[serde(default)]
    name: String,
    hwaddr: Option<String>,
    inet: Option<String>,
}

pub fn parse_lxc_interfaces(json: &Value) -> Vec<IntegrationDeviceInterface> {
    let envelope: Result<LxcInterfaceEnvelope, _> = serde_json::from_value(json.clone());
    let Some(items) = envelope.ok().and_then(|e| e.data) else {
        return Vec::new();
    };

    items
        .into_iter()
        .filter_map(|iface| {
            let name = iface.name.trim();
            if name.is_empty() || name == "lo" || name.starts_with("lo:") {
                return None;
            }

            let mac = iface
                .hwaddr
                .filter(|m| !m.is_empty() && m != "00:00:00:00:00:00")
                .and_then(|m| m.parse::<mac_address::MacAddress>().ok())
                .map(|m| m.to_string());

            let mut ips = Vec::new();
            if let Some(inet) = iface.inet {
                let ip_str = inet.split('/').next().unwrap_or("").trim();
                if let Ok(std::net::IpAddr::V4(ipv4)) = ip_str.parse::<std::net::IpAddr>() {
                    if !ipv4.is_loopback() && !ipv4.is_unspecified() {
                        ips.push(ipv4.to_string());
                    }
                }
            }

            Some(IntegrationDeviceInterface {
                name: name.to_string(),
                mac_address: mac,
                ip_addresses: ips,
            })
        })
        .collect()
}

pub fn merge_interfaces(
    existing: &mut Vec<IntegrationDeviceInterface>,
    new_ifaces: Vec<IntegrationDeviceInterface>,
) {
    for new_iface in new_ifaces {
        let matched = existing.iter_mut().find(|e| {
            if let (Some(ref m1), Some(ref m2)) = (&e.mac_address, &new_iface.mac_address) {
                m1.eq_ignore_ascii_case(m2)
            } else {
                e.name.eq_ignore_ascii_case(&new_iface.name)
            }
        });

        if let Some(target) = matched {
            if target.mac_address.is_none() && new_iface.mac_address.is_some() {
                target.mac_address = new_iface.mac_address;
            }
            for ip in new_iface.ip_addresses {
                if !target
                    .ip_addresses
                    .iter()
                    .any(|existing_ip| existing_ip == &ip)
                {
                    target.ip_addresses.push(ip);
                }
            }
        } else {
            existing.push(new_iface);
        }
    }
}

#[async_trait::async_trait]
impl IntegrationProvider for ProxmoxIntegration {
    fn provider_id(&self) -> &str {
        "proxmox"
    }

    fn integration_type(&self) -> IntegrationType {
        IntegrationType::ProxmoxVE
    }

    async fn health_check(&self) -> Result<()> {
        let url = format!("{}/api2/json/version", self.url);
        let res = self.client.get(&url).send().await?;
        if !res.status().is_success() {
            let status = res.status();
            let body = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "Proxmox health check failed: {} - {}",
                status,
                body
            ));
        }
        Ok(())
    }

    async fn fetch_services(&self) -> Result<Vec<CreateServicePayload>> {
        Ok(Vec::new())
    }

    async fn fetch_dhcp_status(
        &self,
    ) -> Result<(Vec<IntegrationNetwork>, Vec<IntegrationDhcpLease>)> {
        Ok((Vec::new(), Vec::new()))
    }

    async fn fetch_devices(&self) -> Result<Vec<IntegrationDevice>> {
        self.fetch_all_devices().await
    }

    async fn push_static_lease(&self, _mac: &str, _ip: &str, _hostname: &str) -> Result<()> {
        Ok(())
    }

    async fn delete_static_lease(&self, _mac: &str, _ip: &str, _hostname: &str) -> Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_decrypt_field_if_needed_plaintext_and_empty() {
        assert_eq!(decrypt_field_if_needed(""), "");
        assert_eq!(
            decrypt_field_if_needed("my-plain-secret"),
            "my-plain-secret"
        );
    }

    #[test]
    fn test_decrypt_field_if_needed_encrypted() {
        std::env::set_var("ENCRYPTION_KEY", "dev");
        let encrypted = crate::utils::encryption::encrypt("super-token-secret").unwrap();
        assert_eq!(decrypt_field_if_needed(&encrypted), "super-token-secret");
    }

    #[test]
    fn test_build_auth_header_variants() {
        // 1. token_id containing !
        let header = build_auth_header("root@pam!token1", "", "my-secret-uuid").unwrap();
        assert_eq!(header, "PVEAPIToken=root@pam!token1=my-secret-uuid");

        // 2. separate user and token_id
        let header = build_auth_header("token1", "root@pam", "my-secret-uuid").unwrap();
        assert_eq!(header, "PVEAPIToken=root@pam!token1=my-secret-uuid");

        // 3. user containing !
        let header = build_auth_header("", "root@pam!token1", "my-secret-uuid").unwrap();
        assert_eq!(header, "PVEAPIToken=root@pam!token1=my-secret-uuid");

        // 4. token_id already starts with PVEAPIToken=
        let header =
            build_auth_header("PVEAPIToken=root@pam!token1=my-secret-uuid", "", "").unwrap();
        assert_eq!(header, "PVEAPIToken=root@pam!token1=my-secret-uuid");

        // 5. Missing secret
        assert!(build_auth_header("root@pam!token1", "", "").is_err());

        // 6. Missing user and token_id
        assert!(build_auth_header("", "", "secret").is_err());
    }

    #[test]
    fn test_bytes_to_gb() {
        assert_eq!(bytes_to_gb(&json!(8589934592u64)), Some(8));
        assert_eq!(bytes_to_gb(&json!(53687091200u64)), Some(50));
        assert_eq!(bytes_to_gb(&json!("2147483648")), Some(2));
        assert_eq!(bytes_to_gb(&json!(0)), None);
        assert_eq!(bytes_to_gb(&json!(-10)), None);
        assert_eq!(bytes_to_gb(&json!(null)), None);
    }

    #[test]
    fn test_json_to_cpu_cores() {
        assert_eq!(json_to_cpu_cores(&json!(4)), Some(4));
        assert_eq!(json_to_cpu_cores(&json!(8.0)), Some(8));
        assert_eq!(json_to_cpu_cores(&json!("16")), Some(16));
        assert_eq!(json_to_cpu_cores(&json!(0)), None);
        assert_eq!(json_to_cpu_cores(&json!(null)), None);
    }

    #[test]
    fn test_parse_nodes_response() {
        let json = json!({
            "data": [
                {"node": "pve1", "status": "online"},
                {"node": "pve2", "status": "online"},
                {"node": "pve-down", "status": "offline"}
            ]
        });

        let nodes = parse_nodes_response(&json);
        assert_eq!(nodes, vec!["pve1", "pve2"]);
    }

    #[test]
    fn test_parse_vms_response() {
        let json = json!({
            "data": [
                {
                    "vmid": 100,
                    "name": "web-server",
                    "status": "running",
                    "cpus": 4,
                    "maxmem": 8589934592u64,
                    "maxdisk": 53687091200u64
                },
                {
                    "vmid": 101,
                    "name": "",
                    "status": "stopped",
                    "cpus": 2,
                    "maxmem": 4294967296u64,
                    "maxdisk": 21474836480u64
                }
            ]
        });

        let vms = parse_vms_response(&json);
        assert_eq!(vms.len(), 2);

        assert_eq!(vms[0].vmid, 100);
        assert_eq!(vms[0].name, "web-server");
        assert_eq!(vms[0].status, "running");
        assert_eq!(vms[0].cpu_cores, Some(4));
        assert_eq!(vms[0].ram_gb, Some(8));
        assert_eq!(vms[0].storage_gb, Some(50));
        assert_eq!(vms[0].device_type, DeviceType::Vm);

        // Test fallback name when empty
        assert_eq!(vms[1].vmid, 101);
        assert_eq!(vms[1].name, "vm-101");
        assert_eq!(vms[1].status, "stopped");
        assert_eq!(vms[1].cpu_cores, Some(2));
        assert_eq!(vms[1].ram_gb, Some(4));
        assert_eq!(vms[1].storage_gb, Some(20));
        assert_eq!(vms[1].device_type, DeviceType::Vm);
    }

    #[test]
    fn test_parse_lxcs_response() {
        let json = json!({
            "data": [
                {
                    "vmid": 200,
                    "hostname": "pihole-ct",
                    "status": "running",
                    "cpus": 1,
                    "maxmem": 1073741824u64,
                    "maxdisk": 10737418240u64
                }
            ]
        });

        let lxcs = parse_lxcs_response(&json);
        assert_eq!(lxcs.len(), 1);
        assert_eq!(lxcs[0].vmid, 200);
        assert_eq!(lxcs[0].name, "pihole-ct");
        assert_eq!(lxcs[0].status, "running");
        assert_eq!(lxcs[0].cpu_cores, Some(1));
        assert_eq!(lxcs[0].ram_gb, Some(1));
        assert_eq!(lxcs[0].storage_gb, Some(10));
        assert_eq!(lxcs[0].device_type, DeviceType::Lxc);
    }

    #[test]
    fn test_parse_qemu_config() {
        let json = json!({
            "data": {
                "name": "my-vm",
                "net0": "virtio=BC:24:11:AA:BB:CC,bridge=vmbr0,firewall=1",
                "ipconfig0": "ip=192.168.1.100/24,gw=192.168.1.1",
                "net1": "e1000=BC:24:11:AA:BB:CD,bridge=vmbr1"
            }
        });

        let ifaces = parse_qemu_config(&json);
        assert_eq!(ifaces.len(), 2);

        assert_eq!(ifaces[0].name, "net0");
        assert_eq!(ifaces[0].mac_address.as_deref(), Some("BC:24:11:AA:BB:CC"));
        assert_eq!(ifaces[0].ip_addresses, vec!["192.168.1.100"]);

        assert_eq!(ifaces[1].name, "net1");
        assert_eq!(ifaces[1].mac_address.as_deref(), Some("BC:24:11:AA:BB:CD"));
        assert!(ifaces[1].ip_addresses.is_empty());
    }

    #[test]
    fn test_parse_lxc_config() {
        let json = json!({
            "data": {
                "hostname": "my-lxc",
                "net0": "name=eth0,bridge=vmbr0,hwaddr=BC:24:11:55:66:77,ip=192.168.1.101/24,gw=192.168.1.1",
                "net1": "name=eth1,bridge=vmbr1,hwaddr=BC:24:11:55:66:78,ip=dhcp"
            }
        });

        let ifaces = parse_lxc_config(&json);
        assert_eq!(ifaces.len(), 2);

        assert_eq!(ifaces[0].name, "eth0");
        assert_eq!(ifaces[0].mac_address.as_deref(), Some("BC:24:11:55:66:77"));
        assert_eq!(ifaces[0].ip_addresses, vec!["192.168.1.101"]);

        assert_eq!(ifaces[1].name, "eth1");
        assert_eq!(ifaces[1].mac_address.as_deref(), Some("BC:24:11:55:66:78"));
        assert!(ifaces[1].ip_addresses.is_empty());
    }

    #[test]
    fn test_parse_qemu_agent_interfaces() {
        let json = json!({
            "data": {
                "result": [
                    {
                        "name": "lo",
                        "hardware-address": "00:00:00:00:00:00",
                        "ip-addresses": [{"ip-address": "127.0.0.1", "ip-address-type": "ipv4"}]
                    },
                    {
                        "name": "eth0",
                        "hardware-address": "bc:24:11:22:33:44",
                        "ip-addresses": [
                            {"ip-address": "192.168.1.150", "ip-address-type": "ipv4", "prefix": 24},
                            {"ip-address": "fe80::1", "ip-address-type": "ipv6"}
                        ]
                    }
                ]
            }
        });

        let ifaces = parse_qemu_agent_interfaces(&json);
        assert_eq!(ifaces.len(), 1);
        assert_eq!(ifaces[0].name, "eth0");
        assert_eq!(ifaces[0].mac_address.as_deref(), Some("BC:24:11:22:33:44"));
        assert_eq!(ifaces[0].ip_addresses, vec!["192.168.1.150"]);
    }

    #[test]
    fn test_parse_lxc_interfaces() {
        let json = json!({
            "data": [
                {
                    "name": "lo",
                    "hwaddr": "00:00:00:00:00:00",
                    "inet": "127.0.0.1/8"
                },
                {
                    "name": "eth0",
                    "hwaddr": "bc:24:11:dd:ee:ff",
                    "inet": "192.168.1.102/24"
                }
            ]
        });

        let ifaces = parse_lxc_interfaces(&json);
        assert_eq!(ifaces.len(), 1);
        assert_eq!(ifaces[0].name, "eth0");
        assert_eq!(ifaces[0].mac_address.as_deref(), Some("BC:24:11:DD:EE:FF"));
        assert_eq!(ifaces[0].ip_addresses, vec!["192.168.1.102"]);
    }

    #[test]
    fn test_merge_interfaces() {
        let mut existing = vec![IntegrationDeviceInterface {
            name: "net0".to_string(),
            mac_address: Some("BC:24:11:AA:BB:CC".to_string()),
            ip_addresses: vec![],
        }];

        let agent_ifaces = vec![IntegrationDeviceInterface {
            name: "eth0".to_string(),
            mac_address: Some("bc:24:11:aa:bb:cc".to_string()),
            ip_addresses: vec!["192.168.1.150".to_string()],
        }];

        merge_interfaces(&mut existing, agent_ifaces);
        assert_eq!(existing.len(), 1);
        assert_eq!(existing[0].name, "net0");
        assert_eq!(existing[0].ip_addresses, vec!["192.168.1.150"]);
    }
}
