use super::Db;
use crate::models::Integration;
use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

impl Db {
    pub async fn list_integrations(&self) -> Result<Vec<Integration>, anyhow::Error> {
        let rows = sqlx::query_as::<_, Integration>(
            "SELECT id, name, provider_type, config, last_sync_at, status, created_at, updated_at \
             FROM integrations ORDER BY created_at ASC",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn list_active_integrations(&self) -> Result<Vec<Integration>, anyhow::Error> {
        let rows = sqlx::query_as::<_, Integration>(
            "SELECT id, name, provider_type, config, last_sync_at, status, created_at, updated_at \
             FROM integrations WHERE status = 'ACTIVE' ORDER BY created_at ASC",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn get_integration(&self, id: Uuid) -> Result<Option<Integration>, anyhow::Error> {
        let row = sqlx::query_as::<_, Integration>(
            "SELECT id, name, provider_type, config, last_sync_at, status, created_at, updated_at \
             FROM integrations WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn create_integration(
        &self,
        id: Uuid,
        name: &str,
        provider_type: &str,
        config: Value,
    ) -> Result<Integration, anyhow::Error> {
        let row = sqlx::query_as::<_, Integration>(
            "INSERT INTO integrations (id, name, provider_type, config, status, created_at, updated_at) \
             VALUES ($1, $2, $3, $4, 'PENDING', NOW(), NOW()) \
             RETURNING id, name, provider_type, config, last_sync_at, status, created_at, updated_at",
        )
        .bind(id)
        .bind(name)
        .bind(provider_type)
        .bind(config)
        .fetch_one(&self.pool)
        .await?;

        Ok(row)
    }

    pub async fn update_integration_status(
        &self,
        id: Uuid,
        status: &str,
        last_sync_at: Option<DateTime<Utc>>,
    ) -> Result<(), anyhow::Error> {
        if let Some(sync_at) = last_sync_at {
            sqlx::query(
                "UPDATE integrations SET status = $1, last_sync_at = $2, updated_at = NOW() WHERE id = $3",
            )
            .bind(status)
            .bind(sync_at)
            .bind(id)
            .execute(&self.pool)
            .await?;
        } else {
            sqlx::query("UPDATE integrations SET status = $1, updated_at = NOW() WHERE id = $2")
                .bind(status)
                .bind(id)
                .execute(&self.pool)
                .await?;
        }
        Ok(())
    }

    pub async fn delete_integration(&self, id: Uuid) -> Result<bool, anyhow::Error> {
        let res = sqlx::query("DELETE FROM integrations WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }
}
