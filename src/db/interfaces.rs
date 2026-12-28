use super::Db;
use crate::models::{CreateInterfacePayload, Interface};
use std::str::FromStr;
use uuid::Uuid;

impl Db {
    pub async fn create_interface(
        &self,
        device_id: Uuid,
        params: CreateInterfacePayload,
    ) -> Result<Uuid, anyhow::Error> {
        let new_id = Uuid::now_v7();
        let mac_str = params.mac_address.filter(|m| !m.is_empty());

        sqlx::query(
            "INSERT INTO interfaces (id, device_id, name, mac_address, type, created_at) \
             VALUES ($1, $2, $3, CAST($4 AS macaddr), $5, NOW())",
        )
        .bind(new_id)
        .bind(device_id)
        .bind(params.name)
        .bind(mac_str)
        .bind(params.interface_type)
        .execute(&self.pool)
        .await?;

        Ok(new_id)
    }

    pub async fn delete_interface(&self, id: Uuid) -> Result<bool, anyhow::Error> {
        let res = sqlx::query("DELETE FROM interfaces WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn list_interfaces(&self, device_id: Uuid) -> Result<Vec<Interface>, anyhow::Error> {
        let rows = sqlx::query_as::<_, Interface>(
            "SELECT id, device_id, name, mac_address, type \
             FROM interfaces WHERE device_id = $1 ORDER BY name ASC",
        )
        .bind(device_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    pub async fn update_interface(
        &self,
        id: Uuid,
        params: CreateInterfacePayload,
    ) -> Result<Interface, anyhow::Error> {
        let device_id: Uuid = sqlx::query_scalar("SELECT device_id FROM interfaces WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Interface not found"))?;

        let mac_str = params.mac_address.filter(|m| !m.is_empty());
        let mac = mac_str
            .as_deref()
            .and_then(|m| mac_address::MacAddress::from_str(m).ok());

        sqlx::query(
            "UPDATE interfaces SET name = $1, type = $2, mac_address = CAST($3 AS macaddr) WHERE id = $4",
        )
        .bind(&params.name)
        .bind(&params.interface_type)
        .bind(mac_str)
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(Interface {
            id,
            device_id,
            name: params.name,
            mac_address: mac,
            interface_type: Some(params.interface_type),
        })
    }
}
