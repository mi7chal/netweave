use super::Db;
use crate::models::{CreateServicePayload, DashboardService, Service};
use uuid::Uuid;

impl Db {
    pub async fn list_dashboard_services(&self) -> Result<Vec<DashboardService>, anyhow::Error> {
        let rows = sqlx::query_as::<_, DashboardService>(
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
            ORDER BY s.name ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    pub async fn get_service(&self, id: Uuid) -> Result<Option<Service>, anyhow::Error> {
        let row = sqlx::query_as::<_, Service>(
            "SELECT id, device_id, name, base_url, health_endpoint, monitor_interval_seconds, \
             total_checks, successful_checks, is_public, icon_url \
             FROM services WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row)
    }

    pub async fn create_service(
        &self,
        params: CreateServicePayload,
    ) -> Result<Uuid, anyhow::Error> {
        let new_id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO services (id, name, base_url, health_endpoint, device_id, is_public, icon_url) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(new_id)
        .bind(params.name)
        .bind(params.base_url)
        .bind(params.health_endpoint)
        .bind(params.device_id)
        .bind(params.is_public)
        .bind(params.icon_url)
        .execute(&self.pool)
        .await?;

        Ok(new_id)
    }

    pub async fn update_service(
        &self,
        id: Uuid,
        params: CreateServicePayload,
    ) -> Result<bool, anyhow::Error> {
        let res = sqlx::query(
            "UPDATE services SET name = $1, base_url = $2, health_endpoint = $3, \
             device_id = $4, is_public = $5, icon_url = $6 WHERE id = $7",
        )
        .bind(params.name)
        .bind(params.base_url)
        .bind(params.health_endpoint)
        .bind(params.device_id)
        .bind(params.is_public)
        .bind(params.icon_url)
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(res.rows_affected() > 0)
    }

    pub async fn delete_service(&self, id: Uuid) -> Result<bool, anyhow::Error> {
        let res = sqlx::query("DELETE FROM services WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn record_health_check(
        &self,
        service_id: Uuid,
        status: &str,
    ) -> Result<(), anyhow::Error> {
        let check_id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO service_health_checks (id, service_id, status, timestamp) \
             VALUES ($1, $2, $3, NOW())",
        )
        .bind(check_id)
        .bind(service_id)
        .bind(status)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn prune_health_checks(&self, days: u32) -> Result<u64, anyhow::Error> {
        let res = sqlx::query(
            "DELETE FROM service_health_checks WHERE timestamp < NOW() - make_interval(days => $1)",
        )
        .bind(days as i32)
        .execute(&self.pool)
        .await?;
        Ok(res.rows_affected())
    }

    pub async fn get_services_health_history_and_stats(
        &self,
        service_ids: &[Uuid],
    ) -> Result<
        (
            std::collections::HashMap<Uuid, Vec<crate::models::ServiceCheckHistory>>,
            std::collections::HashMap<Uuid, (i64, i64)>,
        ),
        anyhow::Error,
    > {
        if service_ids.is_empty() {
            return Ok((
                std::collections::HashMap::new(),
                std::collections::HashMap::new(),
            ));
        }

        #[derive(sqlx::FromRow)]
        struct HistoryRow {
            service_id: Uuid,
            timestamp: chrono::DateTime<chrono::Utc>,
            status: String,
        }

        let history_rows = sqlx::query_as::<_, HistoryRow>(
            r#"
            SELECT service_id, timestamp, status FROM (
                SELECT service_id, timestamp, status,
                       ROW_NUMBER() OVER (PARTITION BY service_id ORDER BY timestamp DESC) as rn
                FROM service_health_checks
                WHERE service_id = ANY($1)
            ) sub WHERE rn <= 60
            ORDER BY timestamp ASC
            "#,
        )
        .bind(service_ids)
        .fetch_all(&self.pool)
        .await?;

        let mut history_map: std::collections::HashMap<
            Uuid,
            Vec<crate::models::ServiceCheckHistory>,
        > = std::collections::HashMap::new();
        for row in history_rows {
            history_map.entry(row.service_id).or_default().push(
                crate::models::ServiceCheckHistory {
                    timestamp: row.timestamp,
                    status: row.status,
                },
            );
        }

        #[derive(sqlx::FromRow)]
        struct StatsRow {
            service_id: Uuid,
            total_checks: i64,
            up_checks: i64,
        }

        let stats_rows = sqlx::query_as::<_, StatsRow>(
            r#"
            SELECT
                service_id,
                COUNT(*) AS total_checks,
                COUNT(*) FILTER (WHERE status = 'UP') AS up_checks
            FROM service_health_checks
            WHERE service_id = ANY($1) AND timestamp >= NOW() - INTERVAL '7 days'
            GROUP BY service_id
            "#,
        )
        .bind(service_ids)
        .fetch_all(&self.pool)
        .await?;

        let mut stats_map: std::collections::HashMap<Uuid, (i64, i64)> =
            std::collections::HashMap::new();
        for row in stats_rows {
            stats_map.insert(row.service_id, (row.total_checks, row.up_checks));
        }

        Ok((history_map, stats_map))
    }
}
