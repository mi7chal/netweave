use super::{CreateNetworkParams, Db};
use crate::models::Network;
use ipnetwork::IpNetwork;
use uuid::Uuid;

#[derive(sqlx::FromRow)]
struct RawNetwork {
    id: Uuid,
    name: String,
    cidr: IpNetwork,
    vlan_id: Option<i32>,
    gateway: Option<IpNetwork>,
    dns_servers: Option<Vec<IpNetwork>>,
    description: Option<String>,
    assigned_ip_count: i64,
}

impl From<RawNetwork> for Network {
    fn from(r: RawNetwork) -> Self {
        Self {
            id: r.id,
            name: r.name,
            cidr: r.cidr,
            vlan_id: r.vlan_id,
            gateway: r.gateway.map(|g| g.ip()),
            dns_servers: r
                .dns_servers
                .map(|v| v.into_iter().map(|ip| ip.ip()).collect()),
            description: r.description,
            assigned_ip_count: r.assigned_ip_count,
        }
    }
}

impl Db {
    pub async fn list_networks(&self) -> Result<Vec<Network>, anyhow::Error> {
        let rows = sqlx::query_as::<_, RawNetwork>(
            "SELECT id, name, cidr, vlan_id, gateway, dns_servers, description, \
             (SELECT COUNT(*) FROM ip_addresses ip WHERE ip.network_id = networks.id) AS assigned_ip_count \
             FROM networks ORDER BY name ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Network::from).collect())
    }

    pub async fn get_network(&self, id: Uuid) -> Result<Option<Network>, anyhow::Error> {
        let row = sqlx::query_as::<_, RawNetwork>(
            "SELECT id, name, cidr, vlan_id, gateway, dns_servers, description, \
             (SELECT COUNT(*) FROM ip_addresses ip WHERE ip.network_id = networks.id) AS assigned_ip_count \
             FROM networks WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Network::from))
    }

    pub async fn find_network_for_ip(
        &self,
        ip: std::net::IpAddr,
    ) -> Result<Option<Uuid>, anyhow::Error> {
        let ip_net = super::helpers::ip_to_network(ip)?;
        let row: Option<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM networks WHERE cidr >>= $1::inet ORDER BY masklen(cidr) DESC LIMIT 1",
        )
        .bind(ip_net)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|(id,)| id))
    }

    pub async fn create_network(&self, params: CreateNetworkParams) -> Result<Uuid, anyhow::Error> {
        let new_id = Uuid::now_v7();
        let gateway = params
            .gateway
            .map(super::helpers::ip_to_network)
            .transpose()?;
        let dns_servers = params
            .dns_servers
            .map(|v| {
                v.into_iter()
                    .map(super::helpers::ip_to_network)
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;

        sqlx::query(
            "INSERT INTO networks (id, name, cidr, vlan_id, gateway, dns_servers, description) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(new_id)
        .bind(params.name)
        .bind(params.cidr)
        .bind(params.vlan_id)
        .bind(gateway)
        .bind(dns_servers)
        .bind(params.description)
        .execute(&self.pool)
        .await?;

        Ok(new_id)
    }

    pub async fn update_network(
        &self,
        id: Uuid,
        params: CreateNetworkParams,
    ) -> Result<bool, anyhow::Error> {
        let gateway = params
            .gateway
            .map(super::helpers::ip_to_network)
            .transpose()?;
        let dns_servers = params
            .dns_servers
            .map(|v| {
                v.into_iter()
                    .map(super::helpers::ip_to_network)
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;

        let res = sqlx::query(
            "UPDATE networks SET name = $1, cidr = $2, vlan_id = $3, gateway = $4, \
             dns_servers = $5, description = $6 WHERE id = $7",
        )
        .bind(params.name)
        .bind(params.cidr)
        .bind(params.vlan_id)
        .bind(gateway)
        .bind(dns_servers)
        .bind(params.description)
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(res.rows_affected() > 0)
    }

    pub async fn delete_network(&self, id: Uuid) -> Result<bool, anyhow::Error> {
        let res = sqlx::query("DELETE FROM networks WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }
}
