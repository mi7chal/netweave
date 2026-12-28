use crate::integrations::{
    IntegrationDhcpLease, IntegrationNetwork, IntegrationProvider, IntegrationType,
};
use crate::models::CreateServicePayload;
use crate::utils::encryption;
use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;

pub struct AdGuardIntegration {
    url: String,
    username: String,
    password_encrypted: String,
    client: Client,
}

impl AdGuardIntegration {
    pub fn new(config: &Value) -> Result<Self> {
        let mut url = config
            .get("url")
            .and_then(|v| v.as_str())
            .context("Missing URL")?
            .trim_end_matches('/')
            .to_string();

        if !url.starts_with("http://") && !url.starts_with("https://") {
            url = format!("http://{}", url);
        }

        let username = config
            .get("username")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let password_encrypted = config
            .get("password")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let skip_tls_verify = config
            .get("skip_tls_verify")
            .or_else(|| config.get("allow_self_signed"))
            .or_else(|| config.get("insecure_tls"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        Ok(Self {
            url,
            username,
            password_encrypted,
            client: Client::builder()
                .timeout(Duration::from_secs(15))
                .cookie_store(true)
                .danger_accept_invalid_certs(skip_tls_verify)
                .build()?,
        })
    }

    async fn get_password(&self) -> Result<String> {
        if self.password_encrypted.is_empty() {
            return Ok(String::new());
        }
        // Decrypt password with no plaintext fallback
        encryption::decrypt(&self.password_encrypted)
    }

    async fn login(&self) -> Result<()> {
        let password = self.get_password().await?;
        let login_url = format!("{}/control/login", self.url);

        let payload = serde_json::json!({
            "name": self.username,
            "password": password
        });

        tracing::debug!("Attempting AdGuard login to {}", login_url);
        let res = self.client.post(&login_url).json(&payload).send().await?;

        if !res.status().is_success() {
            let status = res.status();
            let body = res.text().await.unwrap_or_default();
            tracing::error!("AdGuard Login Failed: Status={}, Body={}", status, body);
            return Err(anyhow::anyhow!(
                "AdGuard Login Failed: {} - {}",
                status,
                body
            ));
        }

        tracing::info!("AdGuard login successful");
        Ok(())
    }

    async fn ensure_authenticated(&self) -> Result<()> {
        let status_url = format!("{}/control/status", self.url);
        let res = self.client.get(&status_url).send().await?;

        if !res.status().is_success() || res.status() == 403 || res.status() == 401 {
            tracing::debug!(
                "AdGuard session invalid (Status={}), re-authenticating...",
                res.status()
            );
            self.login().await?;
        }
        Ok(())
    }
}

pub fn parse_dhcp_status(json: &Value) -> (Vec<IntegrationNetwork>, Vec<IntegrationDhcpLease>) {
    let mut networks = Vec::new();
    let mut devices = Vec::new();

    // 1. Parse network from v4, conf, or top-level
    let (gateway, mask) = if let Some(v4) = json.get("v4") {
        (
            v4.get("gateway_ip").and_then(|v| v.as_str()),
            v4.get("subnet_mask").and_then(|v| v.as_str()),
        )
    } else if let Some(conf) = json.get("conf") {
        (
            conf.get("gateway_ip").and_then(|v| v.as_str()),
            conf.get("subnet_mask").and_then(|v| v.as_str()),
        )
    } else {
        (
            json.get("gateway_ip").and_then(|v| v.as_str()),
            json.get("subnet_mask").and_then(|v| v.as_str()),
        )
    };

    if let (Some(gateway), Some(mask)) = (gateway, mask) {
        if !gateway.is_empty() && !mask.is_empty() {
            if let (Ok(gw_ip), Ok(m_ip)) = (
                gateway.parse::<std::net::Ipv4Addr>(),
                mask.parse::<std::net::Ipv4Addr>(),
            ) {
                let prefix = u32::from(m_ip).count_ones() as u8;
                let network_addr = std::net::Ipv4Addr::from(u32::from(gw_ip) & u32::from(m_ip));
                let cidr = format!("{}/{}", network_addr, prefix);

                networks.push(IntegrationNetwork {
                    name: format!("AdGuard Network {}", network_addr),
                    cidr,
                    gateway: Some(gateway.to_string()),
                    vlan_id: None,
                });
            }
        }
    }

    // 2. Parse DHCP leases
    #[derive(Deserialize)]
    struct Lease {
        mac: String,
        ip: String,
        hostname: Option<String>,
    }

    if let Some(leases) = json.get("leases").and_then(|l| l.as_array()) {
        for lease_val in leases {
            if let Ok(lease) = serde_json::from_value::<Lease>(lease_val.clone()) {
                devices.push(IntegrationDhcpLease {
                    hostname: lease.hostname.unwrap_or_default(),
                    mac_address: lease.mac,
                    ip_address: lease.ip,
                    is_static: false,
                });
            }
        }
    }

    if let Some(static_leases) = json.get("static_leases").and_then(|l| l.as_array()) {
        for lease_val in static_leases {
            if let Ok(lease) = serde_json::from_value::<Lease>(lease_val.clone()) {
                devices.push(IntegrationDhcpLease {
                    hostname: lease.hostname.unwrap_or_default(),
                    mac_address: lease.mac,
                    ip_address: lease.ip,
                    is_static: true,
                });
            }
        }
    }

    (networks, devices)
}

#[async_trait::async_trait]
impl IntegrationProvider for AdGuardIntegration {
    fn provider_id(&self) -> &str {
        "adguard"
    }

    fn integration_type(&self) -> IntegrationType {
        IntegrationType::AdGuardHome
    }

    async fn health_check(&self) -> Result<()> {
        self.ensure_authenticated().await?;
        Ok(())
    }

    async fn fetch_services(&self) -> Result<Vec<CreateServicePayload>> {
        Ok(Vec::new())
    }

    async fn fetch_dhcp_status(
        &self,
    ) -> Result<(Vec<IntegrationNetwork>, Vec<IntegrationDhcpLease>)> {
        self.ensure_authenticated().await?;
        let url = format!("{}/control/dhcp/status", self.url);
        let res = self.client.get(&url).send().await?;

        if !res.status().is_success() {
            tracing::warn!(
                "AdGuard fetch_dhcp_status: DHCP might be disabled (Status={})",
                res.status()
            );
            return Ok((Vec::new(), Vec::new()));
        }

        let json: Value = res.json().await.unwrap_or(Value::Null);
        Ok(parse_dhcp_status(&json))
    }

    async fn push_static_lease(&self, mac: &str, ip: &str, hostname: &str) -> Result<()> {
        self.ensure_authenticated().await?;
        let url = format!("{}/control/dhcp/add_static_lease", self.url);
        let payload = serde_json::json!({
            "mac": mac,
            "ip": ip,
            "hostname": hostname
        });

        let res = self.client.post(&url).json(&payload).send().await?;
        if !res.status().is_success() {
            let status = res.status();
            let body = res.text().await.unwrap_or_default();
            if status == 400 && body.contains("already exists") {
                tracing::info!("Static lease already exists in AdGuard: {} - {}", mac, ip);
                return Ok(());
            }
            return Err(anyhow::anyhow!(
                "AdGuard push_static_lease Failed: {} - {}",
                status,
                body
            ));
        }
        tracing::info!(
            "Successfully pushed static lease to AdGuard: {} -> {}",
            mac,
            ip
        );
        Ok(())
    }

    async fn delete_static_lease(&self, mac: &str, ip: &str, hostname: &str) -> Result<()> {
        self.ensure_authenticated().await?;
        let url = format!("{}/control/dhcp/remove_static_lease", self.url);
        let payload = serde_json::json!({
            "mac": mac,
            "ip": ip,
            "hostname": hostname
        });

        let res = self.client.post(&url).json(&payload).send().await?;
        if !res.status().is_success() {
            let status = res.status();
            let body = res.text().await.unwrap_or_default();
            if status == 400 {
                tracing::info!(
                    "Static lease might not exist in AdGuard to delete: {} - {}",
                    mac,
                    ip
                );
                return Ok(());
            }
            return Err(anyhow::anyhow!(
                "AdGuard delete_static_lease Failed: {} - {}",
                status,
                body
            ));
        }
        tracing::info!(
            "Successfully deleted static lease from AdGuard: {} -> {}",
            mac,
            ip
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_dhcp_status_nested_v4() {
        let json = json!({
            "v4": {
                "gateway_ip": "192.168.1.1",
                "subnet_mask": "255.255.255.0"
            },
            "leases": [
                {
                    "mac": "aa:bb:cc:dd:ee:01",
                    "ip": "192.168.1.50",
                    "hostname": "phone"
                }
            ],
            "static_leases": [
                {
                    "mac": "aa:bb:cc:dd:ee:02",
                    "ip": "192.168.1.10",
                    "hostname": "server"
                }
            ]
        });

        let (networks, leases) = parse_dhcp_status(&json);
        assert_eq!(networks.len(), 1);
        assert_eq!(networks[0].cidr, "192.168.1.0/24");
        assert_eq!(networks[0].gateway.as_deref(), Some("192.168.1.1"));

        assert_eq!(leases.len(), 2);
        assert_eq!(leases[0].hostname, "phone");
        assert!(!leases[0].is_static);
        assert_eq!(leases[1].hostname, "server");
        assert!(leases[1].is_static);
    }

    #[test]
    fn test_parse_dhcp_status_conf_format() {
        let json = json!({
            "conf": {
                "gateway_ip": "10.0.0.1",
                "subnet_mask": "255.255.0.0"
            },
            "leases": [],
            "static_leases": []
        });

        let (networks, leases) = parse_dhcp_status(&json);
        assert_eq!(networks.len(), 1);
        assert_eq!(networks[0].cidr, "10.0.0.0/16");
        assert!(leases.is_empty());
    }

    #[test]
    fn test_parse_dhcp_status_empty() {
        let json = json!({});
        let (networks, leases) = parse_dhcp_status(&json);
        assert!(networks.is_empty());
        assert!(leases.is_empty());
    }
}
