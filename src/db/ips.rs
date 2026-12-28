use super::{CreateIpParams, Db, UpdateIpParams};
use crate::handlers::common::{AppError, AppResult};
use crate::models::{DeviceIpView, IpAddress, IpStatus, NetworkIpView};
use ipnetwork::IpNetwork;
use uuid::Uuid;

impl Db {
    pub async fn create_ip(&self, params: CreateIpParams) -> AppResult<Uuid> {
        let interface_id = if let Some(iid) = params.interface_id {
            Some(iid)
        } else if let Some(did) = params.device_id {
            let iface: Option<(Uuid,)> = sqlx::query_as(
                "SELECT id FROM interfaces WHERE device_id = $1 ORDER BY name ASC LIMIT 1",
            )
            .bind(did)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
            iface.map(|(id,)| id)
        } else {
            None
        };

        let new_id = Uuid::now_v7();
        let ip_net = super::helpers::ip_to_network(params.ip_address)
            .map_err(|e| AppError::BadRequest(e.to_string()))?;
        let mac_str = params.mac_address.map(|m| m.to_string());

        let sql = r#"
            INSERT INTO ip_addresses (
                id, interface_id, network_id, ip_address, mac_address,
                is_static, status, description
            )
            VALUES ($1, $2, $3, $4, CAST($5 AS macaddr), $6, $7, $8)
            ON CONFLICT (network_id, ip_address)
            DO UPDATE SET
                interface_id = EXCLUDED.interface_id,
                mac_address = COALESCE(EXCLUDED.mac_address, ip_addresses.mac_address),
                is_static = EXCLUDED.is_static,
                status = EXCLUDED.status,
                description = COALESCE(EXCLUDED.description, ip_addresses.description)
            WHERE ip_addresses.interface_id IS NULL AND EXCLUDED.interface_id IS NOT NULL
            RETURNING id
        "#;

        let inserted_id: Option<Uuid> = sqlx::query_scalar(sql)
            .bind(new_id)
            .bind(interface_id)
            .bind(params.network_id)
            .bind(ip_net)
            .bind(mac_str)
            .bind(params.is_static)
            .bind(params.status.as_str())
            .bind(params.description)
            .fetch_optional(&self.pool)
            .await
            .map_err(crate::handlers::common::map_sqlx_error)?;

        inserted_id.ok_or_else(|| AppError::Conflict("IP address is already assigned".into()))
    }

    pub async fn get_ip(&self, id: Uuid) -> Result<Option<IpAddress>, anyhow::Error> {
        #[derive(sqlx::FromRow)]
        struct RawIp {
            id: Uuid,
            network_id: Uuid,
            interface_id: Option<Uuid>,
            ip_address: IpNetwork,
            mac_address: Option<mac_address::MacAddress>,
            status: IpStatus,
            description: Option<String>,
            is_static: bool,
        }

        let raw = sqlx::query_as::<_, RawIp>(
            "SELECT id, network_id, interface_id, ip_address, mac_address, status, description, is_static \
             FROM ip_addresses WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(raw.map(|r| IpAddress {
            id: r.id,
            network_id: r.network_id,
            interface_id: r.interface_id,
            ip_address: r.ip_address.ip(),
            mac_address: r.mac_address,
            status: r.status,
            description: r.description,
            is_static: r.is_static,
        }))
    }

    pub async fn list_device_ips(
        &self,
        device_id: Uuid,
    ) -> Result<Vec<DeviceIpView>, anyhow::Error> {
        #[derive(sqlx::FromRow)]
        struct RawDeviceIp {
            id: Uuid,
            device_id: Uuid,
            interface_name: String,
            ip_address: IpNetwork,
            mac_address: Option<mac_address::MacAddress>,
            is_static: bool,
            status: IpStatus,
            network_name: String,
            network_cidr: IpNetwork,
        }

        let rows = sqlx::query_as::<_, RawDeviceIp>(
            r#"
            SELECT
                ip.id,
                i.device_id,
                i.name AS interface_name,
                ip.ip_address,
                ip.mac_address,
                ip.is_static,
                ip.status,
                n.name AS network_name,
                n.cidr AS network_cidr
            FROM ip_addresses ip
            JOIN interfaces i ON ip.interface_id = i.id
            JOIN networks n ON ip.network_id = n.id
            WHERE i.device_id = $1
            ORDER BY ip.ip_address ASC
            "#,
        )
        .bind(device_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| DeviceIpView {
                id: r.id,
                device_id: r.device_id,
                interface_name: r.interface_name,
                ip_address: r.ip_address.ip(),
                mac_address: r.mac_address,
                is_static: Some(r.is_static),
                status: Some(r.status),
                network_name: Some(r.network_name),
                network_cidr: Some(r.network_cidr),
            })
            .collect())
    }

    pub async fn list_network_ips(
        &self,
        network_id: Uuid,
    ) -> Result<Vec<NetworkIpView>, anyhow::Error> {
        #[derive(sqlx::FromRow)]
        struct RawNetworkIp {
            id: Uuid,
            ip_address: IpNetwork,
            mac_address: Option<mac_address::MacAddress>,
            status: IpStatus,
            description: Option<String>,
            device_id: Option<Uuid>,
            device_hostname: Option<String>,
            interface_name: Option<String>,
        }

        let rows = sqlx::query_as::<_, RawNetworkIp>(
            r#"
            SELECT
                ip.id,
                ip.ip_address,
                ip.mac_address,
                ip.status,
                ip.description,
                d.id AS device_id,
                d.hostname AS device_hostname,
                i.name AS interface_name
            FROM ip_addresses ip
            LEFT JOIN interfaces i ON ip.interface_id = i.id
            LEFT JOIN devices d ON i.device_id = d.id
            WHERE ip.network_id = $1
            ORDER BY ip.ip_address ASC
            "#,
        )
        .bind(network_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| NetworkIpView {
                id: r.id,
                ip_address: r.ip_address.ip(),
                mac_address: r.mac_address,
                status: r.status,
                description: r.description,
                device_id: r.device_id,
                device_hostname: r.device_hostname,
                interface_name: r.interface_name,
            })
            .collect())
    }

    pub async fn delete_ip(&self, id: Uuid) -> Result<bool, anyhow::Error> {
        let res = sqlx::query("DELETE FROM ip_addresses WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn update_ip(&self, params: UpdateIpParams) -> Result<IpAddress, anyhow::Error> {
        let mut updates = Vec::new();
        let mut param_idx = 1;

        if params.ip_address.is_some() {
            updates.push(format!("ip_address = ${param_idx}"));
            param_idx += 1;
        }
        if params.is_static.is_some() {
            updates.push(format!("is_static = ${param_idx}"));
            param_idx += 1;
        }
        if params.status.is_some() {
            updates.push(format!("status = ${param_idx}"));
            param_idx += 1;
        }
        if let Some(desc_opt) = &params.description {
            if desc_opt.is_some() {
                updates.push(format!("description = ${param_idx}"));
                param_idx += 1;
            } else {
                updates.push("description = NULL".to_string());
            }
        }
        if let Some(mac_opt) = &params.mac_address {
            if mac_opt.is_some() {
                updates.push(format!("mac_address = CAST(${param_idx} AS macaddr)"));
                param_idx += 1;
            } else {
                updates.push("mac_address = NULL".to_string());
            }
        }

        if !updates.is_empty() {
            let sql = format!(
                "UPDATE ip_addresses SET {} WHERE id = ${param_idx}",
                updates.join(", ")
            );
            let mut q = sqlx::query(sqlx::AssertSqlSafe(sql));

            if let Some(ip) = params.ip_address {
                let ip_net = super::helpers::ip_to_network(ip)?;
                q = q.bind(ip_net);
            }
            if let Some(is_static) = params.is_static {
                q = q.bind(is_static);
            }
            if let Some(status) = params.status {
                q = q.bind(status.as_str());
            }
            if let Some(Some(desc)) = params.description {
                q = q.bind(desc);
            }
            if let Some(Some(mac)) = params.mac_address {
                q = q.bind(mac.to_string());
            }
            q = q.bind(params.ip_id);

            q.execute(&self.pool).await?;
        }

        self.get_ip(params.ip_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("IP address not found"))
    }

    pub async fn check_ip_conflict(
        &self,
        ip: std::net::IpAddr,
        exclude_id: Uuid,
    ) -> Result<bool, anyhow::Error> {
        let ip_net = super::helpers::ip_to_network(ip)?;
        let count: Option<(i64,)> = sqlx::query_as(
            "SELECT COUNT(*) FROM ip_addresses \
             WHERE network_id = (SELECT id FROM networks WHERE cidr >>= $1::inet ORDER BY masklen(cidr) DESC LIMIT 1) \
             AND ip_address = $1 AND id != $2",
        )
        .bind(ip_net)
        .bind(exclude_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(count.map(|(c,)| c > 0).unwrap_or(false))
    }
}
