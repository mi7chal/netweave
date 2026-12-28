use super::Db;
use crate::integrations::{IntegrationDevice, IntegrationDhcpLease, IntegrationNetwork};
use anyhow::Result;
use uuid::Uuid;

impl Db {
    pub async fn upsert_imported_device(&self, dev: &IntegrationDevice) -> Result<Uuid> {
        let mut existing_device_id: Option<Uuid> = None;
        for iface in &dev.interfaces {
            if let Some(ref mac) = iface.mac_address {
                let found: Option<(Uuid,)> = sqlx::query_as(
                    "SELECT device_id FROM interfaces WHERE mac_address = CAST($1 AS macaddr) LIMIT 1",
                )
                .bind(mac.to_lowercase())
                .fetch_optional(&self.pool)
                .await?;
                if let Some((did,)) = found {
                    existing_device_id = Some(did);
                    break;
                }
            }
        }

        if existing_device_id.is_none() {
            let found: Option<(Uuid,)> =
                sqlx::query_as("SELECT id FROM devices WHERE hostname = $1 LIMIT 1")
                    .bind(&dev.name)
                    .fetch_optional(&self.pool)
                    .await?;
            if let Some((did,)) = found {
                existing_device_id = Some(did);
            }
        }

        let device_type_str = dev.device_type.as_str();
        let cpu_cores_i16 = dev.cpu_cores.map(|c| c as i16);
        let ram_gb_f32 = dev.ram_gb.map(|r| r as f32);
        let storage_gb_f32 = dev.storage_gb.map(|s| s as f32);
        let os_info_str = dev.os_info.as_deref().unwrap_or("Proxmox VE");

        match existing_device_id {
            Some(did) => {
                sqlx::query(
                    "UPDATE devices SET type = $1, cpu_cores = COALESCE($2, cpu_cores), \
                     ram_gb = COALESCE($3, ram_gb), storage_gb = COALESCE($4, storage_gb), \
                     os_info = COALESCE(os_info, $5) WHERE id = $6",
                )
                .bind(device_type_str)
                .bind(cpu_cores_i16)
                .bind(ram_gb_f32)
                .bind(storage_gb_f32)
                .bind(os_info_str)
                .bind(did)
                .execute(&self.pool)
                .await?;
                Ok(did)
            }
            None => {
                let new_id = Uuid::now_v7();
                sqlx::query(
                    "INSERT INTO devices (id, hostname, type, cpu_cores, ram_gb, storage_gb, os_info, created_at) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, NOW())",
                )
                .bind(new_id)
                .bind(&dev.name)
                .bind(device_type_str)
                .bind(cpu_cores_i16)
                .bind(ram_gb_f32)
                .bind(storage_gb_f32)
                .bind(os_info_str)
                .execute(&self.pool)
                .await?;
                Ok(new_id)
            }
        }
    }

    pub async fn upsert_imported_interface(
        &self,
        device_id: Uuid,
        name: &str,
        mac_clean: Option<&str>,
    ) -> Result<Uuid> {
        if let Some(mac) = mac_clean {
            let found: Option<(Uuid,)> = sqlx::query_as(
                "SELECT id FROM interfaces WHERE device_id = $1 AND mac_address = CAST($2 AS macaddr) LIMIT 1",
            )
            .bind(device_id)
            .bind(mac)
            .fetch_optional(&self.pool)
            .await?;
            if let Some((id,)) = found {
                return Ok(id);
            }
        }

        let found: Option<(Uuid, Option<mac_address::MacAddress>)> = sqlx::query_as(
            "SELECT id, mac_address FROM interfaces WHERE device_id = $1 AND name = $2 LIMIT 1",
        )
        .bind(device_id)
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;

        if let Some((id, existing_mac)) = found {
            if existing_mac.is_none() && mac_clean.is_some() {
                let _ = sqlx::query(
                    "UPDATE interfaces SET mac_address = CAST($1 AS macaddr) WHERE id = $2",
                )
                .bind(mac_clean)
                .bind(id)
                .execute(&self.pool)
                .await;
            }
            return Ok(id);
        }

        let new_iface_id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO interfaces (id, device_id, name, mac_address, type, created_at) \
             VALUES ($1, $2, $3, CAST($4 AS macaddr), 'virtual', NOW())",
        )
        .bind(new_iface_id)
        .bind(device_id)
        .bind(name)
        .bind(mac_clean)
        .execute(&self.pool)
        .await?;
        Ok(new_iface_id)
    }

    pub async fn sync_imported_devices(
        &self,
        devices: Vec<IntegrationDevice>,
        integration_name: &str,
    ) -> Result<()> {
        tracing::info!(
            "Syncing {} devices from integration '{}'",
            devices.len(),
            integration_name
        );

        let all_networks = self.list_networks().await?;

        for dev in devices {
            let device_id = self.upsert_imported_device(&dev).await?;

            if dev.interfaces.is_empty() {
                let eth0_exists: Option<(Uuid,)> =
                    sqlx::query_as("SELECT id FROM interfaces WHERE device_id = $1 LIMIT 1")
                        .bind(device_id)
                        .fetch_optional(&self.pool)
                        .await?;

                if eth0_exists.is_none() {
                    let _ = self
                        .create_interface(
                            device_id,
                            crate::models::CreateInterfacePayload {
                                name: "eth0".to_string(),
                                mac_address: None,
                                interface_type: "virtual".to_string(),
                            },
                        )
                        .await;
                }
                continue;
            }

            for iface in &dev.interfaces {
                let mac_clean = iface.mac_address.as_deref().map(|m| m.to_lowercase());
                let final_iface_id = self
                    .upsert_imported_interface(device_id, &iface.name, mac_clean.as_deref())
                    .await?;

                for ip_str in &iface.ip_addresses {
                    let Ok(std::net::IpAddr::V4(ipv4)) = ip_str.parse::<std::net::IpAddr>() else {
                        continue;
                    };
                    let ip_addr = std::net::IpAddr::V4(ipv4);

                    let Some(network) = all_networks.iter().find(|n| n.cidr.contains(ip_addr))
                    else {
                        tracing::warn!(
                            "Skipping IP sync for {}: no matching network for IP {}",
                            dev.name,
                            ip_str
                        );
                        continue;
                    };

                    let _ = self
                        .create_ip(crate::db::CreateIpParams {
                            network_id: network.id,
                            device_id: Some(device_id),
                            interface_id: Some(final_iface_id),
                            ip_address: ip_addr,
                            mac_address: mac_clean.as_deref().and_then(|m| m.parse().ok()),
                            is_static: true,
                            status: crate::models::IpStatus::Active,
                            description: Some(format!(
                                "Imported from Proxmox VE ({})",
                                integration_name
                            )),
                        })
                        .await;
                }
            }
        }

        Ok(())
    }

    pub async fn sync_networks(
        &self,
        fetched: Vec<IntegrationNetwork>,
        integration_name: &str,
    ) -> Result<()> {
        tracing::info!(
            "Integration {} returned {} networks",
            integration_name,
            fetched.len()
        );

        let mut known_networks = self.list_networks().await?;

        for net in fetched {
            let already_exists = known_networks
                .iter()
                .any(|n| n.cidr.to_string() == net.cidr);
            if already_exists {
                continue;
            }

            tracing::info!(
                "Auto-importing network {} ({}) from integration",
                net.name,
                net.cidr
            );

            use std::str::FromStr;
            let cidr = ipnetwork::IpNetwork::from_str(&net.cidr)
                .map_err(|e| anyhow::anyhow!("Invalid CIDR from integration: {}", e))?;
            let gateway = net.gateway.and_then(|g| g.parse::<std::net::IpAddr>().ok());

            self.create_network(crate::db::CreateNetworkParams {
                name: net.name,
                cidr,
                gateway,
                vlan_id: net.vlan_id,
                dns_servers: None,
                description: Some(format!(
                    "Auto-imported from {} integration",
                    integration_name
                )),
            })
            .await?;

            known_networks = self.list_networks().await?;
        }

        Ok(())
    }

    pub async fn sync_devices(&self, leases: Vec<IntegrationDhcpLease>) -> Result<()> {
        let all_networks = self.list_networks().await?;

        for lease in leases {
            // Skip IPv6
            if let Ok(std::net::IpAddr::V6(_)) = lease.ip_address.parse::<std::net::IpAddr>() {
                continue;
            }

            let mac = lease.mac_address.to_lowercase();
            let device_id = self.ensure_device_for_mac(&mac, &lease.hostname).await?;

            let matched_network = all_networks.iter().find(|n| {
                lease
                    .ip_address
                    .parse::<std::net::IpAddr>()
                    .map(|ip| n.cidr.contains(ip))
                    .unwrap_or(false)
            });

            let Some(network) = matched_network else {
                tracing::warn!(
                    "Skipping IP sync for {}: no matching network for IP {}",
                    lease.hostname,
                    lease.ip_address
                );
                continue;
            };

            self.sync_ip_for_device(&lease, &mac, device_id, network.id)
                .await?;
        }

        Ok(())
    }

    pub async fn ensure_device_for_mac(&self, mac: &str, hostname: &str) -> Result<Uuid> {
        let existing: Option<(Uuid,)> = sqlx::query_as(
            "SELECT device_id FROM interfaces WHERE mac_address = CAST($1 AS macaddr) LIMIT 1",
        )
        .bind(mac)
        .fetch_optional(&self.pool)
        .await?;

        if let Some((device_id,)) = existing {
            return Ok(device_id);
        }

        let new_device_id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO devices (id, hostname, type, created_at) VALUES ($1, $2, 'PHYSICAL', NOW())",
        )
        .bind(new_device_id)
        .bind(hostname)
        .execute(&self.pool)
        .await?;

        self.create_interface(
            new_device_id,
            crate::models::CreateInterfacePayload {
                name: "eth0".to_string(),
                mac_address: Some(mac.to_string()),
                interface_type: "ethernet".to_string(),
            },
        )
        .await?;

        Ok(new_device_id)
    }

    pub async fn sync_ip_for_device(
        &self,
        lease: &IntegrationDhcpLease,
        mac: &str,
        device_id: Uuid,
        network_id: Uuid,
    ) -> Result<()> {
        let ip_str = &lease.ip_address;

        let existing_ip: Option<(Uuid, Option<Uuid>, bool)> = sqlx::query_as(
            "SELECT id, interface_id, is_static FROM ip_addresses WHERE ip_address = CAST($1 AS inet)",
        )
        .bind(ip_str)
        .fetch_optional(&self.pool)
        .await?;

        let should_create = match &existing_ip {
            None => true,
            Some((_, iface_id, _)) => iface_id.is_none(),
        };

        if should_create {
            let interface_id: Uuid = sqlx::query_scalar(
                "SELECT id FROM interfaces WHERE mac_address = CAST($1 AS macaddr) LIMIT 1",
            )
            .bind(mac)
            .fetch_optional(&self.pool)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Interface not found after creation/check"))?;

            use std::str::FromStr;
            let _ = self
                .create_ip(crate::db::CreateIpParams {
                    network_id,
                    device_id: Some(device_id),
                    interface_id: Some(interface_id),
                    ip_address: ip_str
                        .parse()
                        .unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED)),
                    mac_address: mac_address::MacAddress::from_str(mac).ok(),
                    is_static: lease.is_static,
                    status: crate::models::IpStatus::Active,
                    description: Some("Synced from Integration".to_string()),
                })
                .await;
        } else if let Some((ip_id, _, db_is_static)) = existing_ip {
            if lease.is_static && !db_is_static {
                tracing::info!(
                    "Upgrading existing IP {} to static based on integration sync.",
                    ip_str
                );
                let _ = sqlx::query("UPDATE ip_addresses SET is_static = TRUE WHERE id = $1")
                    .bind(ip_id)
                    .execute(&self.pool)
                    .await;
            }
        }

        Ok(())
    }
}
