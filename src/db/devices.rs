use crate::db::Db;
use crate::models::{
    CreateDevicePayload, DashboardService, Device, DeviceListView, DeviceType, Interface,
    InterfaceWithIps, IpAddress,
};
use chrono::{DateTime, Utc};
use ipnetwork::IpNetwork;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(sqlx::FromRow)]
struct RawDeviceListRow {
    id: Uuid,
    parent_device_id: Option<Uuid>,
    hostname: String,
    #[sqlx(rename = "type")]
    device_type: DeviceType,
    cpu_cores: Option<i16>,
    ram_gb: Option<f32>,
    storage_gb: Option<f32>,
    os_info: Option<String>,
    created_at: DateTime<Utc>,
    primary_ip: Option<IpNetwork>,
    mac_address: Option<mac_address::MacAddress>,
    is_static: Option<bool>,
}

#[derive(sqlx::FromRow)]
struct RawIpRow {
    id: Uuid,
    network_id: Uuid,
    interface_id: Option<Uuid>,
    ip_address: IpNetwork,
    mac_address: Option<mac_address::MacAddress>,
    status: crate::models::IpStatus,
    description: Option<String>,
    is_static: bool,
}

pub struct DeviceDetailsRaw {
    pub device: Device,
    pub interfaces: Vec<InterfaceWithIps>,
    pub services: Vec<DashboardService>,
}

impl Db {
    pub async fn get_device_hostname(&self, id: Uuid) -> Result<Option<String>, anyhow::Error> {
        let hostname: Option<(String,)> =
            sqlx::query_as("SELECT hostname FROM devices WHERE id = $1")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;
        Ok(hostname.map(|(h,)| h))
    }

    pub async fn get_device_interface(
        &self,
        device_id: Uuid,
        interface_id: Uuid,
    ) -> Result<Option<Interface>, anyhow::Error> {
        let iface = sqlx::query_as::<_, Interface>(
            "SELECT id, device_id, name, mac_address, type \
             FROM interfaces WHERE id = $1 AND device_id = $2",
        )
        .bind(interface_id)
        .bind(device_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(iface)
    }

    pub async fn get_primary_interface_mac(
        &self,
        device_id: Uuid,
    ) -> Result<Option<mac_address::MacAddress>, anyhow::Error> {
        let row: Option<(Option<mac_address::MacAddress>,)> = sqlx::query_as(
            "SELECT mac_address FROM interfaces WHERE device_id = $1 ORDER BY name ASC LIMIT 1",
        )
        .bind(device_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.and_then(|(mac,)| mac))
    }

    pub async fn list_devices(
        &self,
        search: Option<String>,
    ) -> Result<Vec<DeviceListView>, anyhow::Error> {
        let search_pattern = search
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{}%", s));

        let sql = r#"
            SELECT
                d.id,
                d.parent_device_id,
                d.hostname,
                d.type,
                d.cpu_cores,
                d.ram_gb,
                d.storage_gb,
                d.os_info,
                d.created_at,
                (
                    SELECT ip.ip_address
                    FROM interfaces i
                    JOIN ip_addresses ip ON ip.interface_id = i.id
                    WHERE i.device_id = d.id
                    ORDER BY ip.is_static DESC, (i.name = 'eth0') DESC, i.name ASC
                    LIMIT 1
                ) AS primary_ip,
                (
                    SELECT i.mac_address
                    FROM interfaces i
                    WHERE i.device_id = d.id
                    ORDER BY (i.name = 'eth0') DESC, i.name ASC
                    LIMIT 1
                ) AS mac_address,
                (
                    SELECT ip.is_static
                    FROM interfaces i
                    JOIN ip_addresses ip ON ip.interface_id = i.id
                    WHERE i.device_id = d.id
                    ORDER BY ip.is_static DESC, (i.name = 'eth0') DESC, i.name ASC
                    LIMIT 1
                ) AS is_static
            FROM devices d
            WHERE ($1::text IS NULL OR (
                d.hostname ILIKE $1
                OR d.type ILIKE $1
                OR d.os_info ILIKE $1
                OR EXISTS (
                    SELECT 1 FROM interfaces i
                    LEFT JOIN ip_addresses ip ON ip.interface_id = i.id
                    WHERE i.device_id = d.id
                    AND (i.mac_address::text ILIKE $1 OR ip.ip_address::text ILIKE $1)
                )
            ))
            ORDER BY d.hostname ASC
        "#;

        let rows = sqlx::query_as::<_, RawDeviceListRow>(sql)
            .bind(search_pattern)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows
            .into_iter()
            .map(|r| DeviceListView {
                id: r.id,
                parent_device_id: r.parent_device_id,
                hostname: r.hostname,
                device_type: r.device_type,
                cpu_cores: r.cpu_cores.map(|c| c as i32),
                ram_gb: r.ram_gb.map(|rg| rg.round() as i32),
                storage_gb: r.storage_gb.map(|s| s.round() as i32),
                os_info: r.os_info,
                created_at: r.created_at,
                primary_ip: r.primary_ip.map(|ip| ip.ip()),
                mac_address: r.mac_address,
                is_static: r.is_static,
            })
            .collect())
    }

    pub async fn get_device_details(
        &self,
        id: Uuid,
    ) -> Result<Option<DeviceDetailsRaw>, anyhow::Error> {
        let device = sqlx::query_as::<_, Device>(
            "SELECT id, parent_device_id, hostname, type, cpu_cores, ram_gb, storage_gb, os_info, meta_data, created_at \
             FROM devices WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        let device = match device {
            Some(d) => d,
            None => return Ok(None),
        };

        let interfaces = sqlx::query_as::<_, Interface>(
            "SELECT id, device_id, name, mac_address, type \
             FROM interfaces WHERE device_id = $1 ORDER BY name ASC",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;

        let interface_ids: Vec<Uuid> = interfaces.iter().map(|i| i.id).collect();
        let mut ips_map: HashMap<Uuid, Vec<IpAddress>> = HashMap::new();

        if !interface_ids.is_empty() {
            let ip_rows = sqlx::query_as::<_, RawIpRow>(
                "SELECT id, network_id, interface_id, ip_address, mac_address, status, description, is_static \
                 FROM ip_addresses WHERE interface_id = ANY($1) ORDER BY ip_address ASC",
            )
            .bind(&interface_ids)
            .fetch_all(&self.pool)
            .await?;

            for row in ip_rows {
                if let Some(iface_id) = row.interface_id {
                    ips_map.entry(iface_id).or_default().push(IpAddress {
                        id: row.id,
                        network_id: row.network_id,
                        interface_id: row.interface_id,
                        ip_address: row.ip_address.ip(),
                        mac_address: row.mac_address,
                        status: row.status,
                        description: row.description,
                        is_static: row.is_static,
                    });
                }
            }
        }

        let interfaces_with_ips = interfaces
            .into_iter()
            .map(|iface| {
                let ips = ips_map.remove(&iface.id).unwrap_or_default();
                InterfaceWithIps {
                    interface: iface,
                    ips,
                }
            })
            .collect();

        let services = sqlx::query_as::<_, DashboardService>(
            r#"
            SELECT
                s.id,
                s.name,
                s.base_url,
                s.health_endpoint,
                COALESCE(s.is_public, false) AS is_public,
                COALESCE(s.total_checks, 0) AS total_checks,
                COALESCE(s.successful_checks, 0) AS successful_checks,
                COALESCE(d.hostname, '') AS device_hostname,
                s.device_id,
                s.icon_url
            FROM services s
            LEFT JOIN devices d ON s.device_id = d.id
            WHERE s.device_id = $1
            ORDER BY s.name ASC
            "#,
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;

        Ok(Some(DeviceDetailsRaw {
            device,
            interfaces: interfaces_with_ips,
            services,
        }))
    }

    pub async fn create_device(&self, params: CreateDevicePayload) -> Result<Uuid, anyhow::Error> {
        let new_id = Uuid::now_v7();
        let mut txn = self.pool.begin().await?;

        sqlx::query(
            "INSERT INTO devices (id, parent_device_id, hostname, type, os_info, cpu_cores, ram_gb, storage_gb, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW())",
        )
        .bind(new_id)
        .bind(params.parent_device_id)
        .bind(&params.hostname)
        .bind(&params.device_type)
        .bind(&params.os_info)
        .bind(params.cpu_cores)
        .bind(params.ram_gb)
        .bind(params.storage_gb)
        .execute(&mut *txn)
        .await?;

        // Create default interface eth0
        let interface_id = Uuid::now_v7();
        let mac_str = params.mac_address.filter(|m| !m.is_empty());
        sqlx::query(
            "INSERT INTO interfaces (id, device_id, name, mac_address, type, created_at) \
             VALUES ($1, $2, $3, CAST($4 AS macaddr), $5, NOW())",
        )
        .bind(interface_id)
        .bind(new_id)
        .bind("eth0")
        .bind(&mac_str)
        .bind("ethernet")
        .execute(&mut *txn)
        .await?;

        // Optional static IP
        if let Some(ip_str) = params.ip_address.filter(|ip| !ip.is_empty()) {
            if let Ok(ip_addr) = ip_str.parse::<std::net::IpAddr>() {
                #[derive(sqlx::FromRow)]
                struct NetRow {
                    id: Uuid,
                    cidr: IpNetwork,
                }
                let all_networks: Vec<NetRow> = sqlx::query_as("SELECT id, cidr FROM networks")
                    .fetch_all(&mut *txn)
                    .await?;

                if let Some(network) = all_networks.iter().find(|n| n.cidr.contains(ip_addr)) {
                    let ip_network = crate::db::helpers::ip_to_network(ip_addr)?;
                    sqlx::query(
                        "INSERT INTO ip_addresses (id, interface_id, network_id, ip_address, is_static, status) \
                         VALUES ($1, $2, $3, $4, TRUE, 'ACTIVE') \
                         ON CONFLICT (network_id, ip_address) DO NOTHING",
                    )
                    .bind(Uuid::now_v7())
                    .bind(interface_id)
                    .bind(network.id)
                    .bind(ip_network)
                    .execute(&mut *txn)
                    .await?;
                } else {
                    tracing::warn!(
                        "No matching network found for IP {}, skipping IP assignment",
                        ip_addr
                    );
                }
            }
        }

        txn.commit().await?;
        Ok(new_id)
    }

    pub async fn update_device(
        &self,
        id: Uuid,
        params: CreateDevicePayload,
    ) -> Result<bool, anyhow::Error> {
        let mut txn = self.pool.begin().await?;

        let res = sqlx::query(
            "UPDATE devices SET parent_device_id = $1, hostname = $2, type = $3, os_info = $4, \
             cpu_cores = $5, ram_gb = $6, storage_gb = $7 WHERE id = $8",
        )
        .bind(params.parent_device_id)
        .bind(&params.hostname)
        .bind(&params.device_type)
        .bind(&params.os_info)
        .bind(params.cpu_cores)
        .bind(params.ram_gb)
        .bind(params.storage_gb)
        .bind(id)
        .execute(&mut *txn)
        .await?;

        if res.rows_affected() == 0 {
            return Ok(false);
        }

        if let Some(mac_str) = params.mac_address {
            if mac_str.parse::<mac_address::MacAddress>().is_ok() {
                let eth0: Option<(Uuid,)> = sqlx::query_as(
                    "SELECT id FROM interfaces WHERE device_id = $1 AND name = 'eth0'",
                )
                .bind(id)
                .fetch_optional(&mut *txn)
                .await?;

                if let Some((eth0_id,)) = eth0 {
                    sqlx::query(
                        "UPDATE interfaces SET mac_address = CAST($1 AS macaddr) WHERE id = $2",
                    )
                    .bind(&mac_str)
                    .bind(eth0_id)
                    .execute(&mut *txn)
                    .await?;
                } else {
                    sqlx::query(
                        "INSERT INTO interfaces (id, device_id, name, mac_address, type, created_at) \
                         VALUES ($1, $2, 'eth0', CAST($3 AS macaddr), 'ethernet', NOW())",
                    )
                    .bind(Uuid::now_v7())
                    .bind(id)
                    .bind(&mac_str)
                    .execute(&mut *txn)
                    .await?;
                }
            }
        }

        txn.commit().await?;
        Ok(true)
    }

    pub async fn delete_device(&self, id: Uuid) -> Result<bool, anyhow::Error> {
        let res = sqlx::query("DELETE FROM devices WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }
}
