use crate::AppState;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceStatus {
    Up,
    Down,
}
use futures::stream::{self, StreamExt};
use std::time::Duration;
use tokio::time::sleep;

const REQUEST_TIMEOUT_SECS: u64 = 10;
const RETRY_ATTEMPTS: usize = 3;
const RETRY_DELAY_SECS: u64 = 5;
const PRUNE_EVERY_CYCLES: u64 = 60;

pub async fn start_monitoring(state: AppState) {
    tracing::info!("Starting service monitoring background task...");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .danger_accept_invalid_certs(state.config.monitor_allow_self_signed)
        .build()
        .expect("Failed to build monitoring HTTP client");

    let mut cycle: u64 = 0;
    loop {
        tracing::debug!("Running service health checks...");
        if let Err(e) =
            check_all_services(&state, &client, cycle.is_multiple_of(PRUNE_EVERY_CYCLES)).await
        {
            tracing::error!("Error in monitoring loop: {}", e);
        }
        cycle = cycle.wrapping_add(1);
        sleep(Duration::from_secs(60)).await;
    }
}

async fn check_all_services(
    state: &AppState,
    client: &reqwest::Client,
    should_prune: bool,
) -> anyhow::Result<()> {
    let services = state.db.list_dashboard_services().await?;

    // Concurrently run health checks with buffer_unordered(10)
    stream::iter(services)
        .map(|service| {
            let client = client.clone();
            let state = state.clone();
            async move {
                let url = if let Some(endpoint) = &service.health_endpoint {
                    format!(
                        "{}/{}",
                        service.base_url.trim_end_matches('/'),
                        endpoint.trim_start_matches('/')
                    )
                } else {
                    service.base_url.clone()
                };

                let (status, _) = check_service_status_with_retry(&client, &url).await;
                let status_str = match status {
                    ServiceStatus::Up => "UP",
                    ServiceStatus::Down => "DOWN",
                };

                if let Err(e) = state.db.record_health_check(service.id, status_str).await {
                    tracing::warn!("Failed to insert service health check record: {}", e);
                }
            }
        })
        .buffer_unordered(10)
        .collect::<Vec<()>>()
        .await;

    // Prune history older than 7 days hourly to keep DB healthy
    if should_prune {
        if let Err(e) = state.db.prune_health_checks(7).await {
            tracing::warn!("Failed to prune old service health checks: {}", e);
        }
    }
    state
        .events_tx
        .send("{\"type\":\"services_updated\"}".to_string())
        .ok();

    Ok(())
}

async fn check_service_status_with_retry(
    client: &reqwest::Client,
    url: &str,
) -> (ServiceStatus, bool) {
    for attempt in 1..=RETRY_ATTEMPTS {
        match client.get(url).send().await {
            // Treat HTTP 2xx, 3xx, 401, and 403 as UP (authenticated services responding)
            Ok(response)
                if response.status().is_success()
                    || response.status() == reqwest::StatusCode::UNAUTHORIZED
                    || response.status() == reqwest::StatusCode::FORBIDDEN
                    || response.status().is_redirection() =>
            {
                return (ServiceStatus::Up, true);
            }
            Ok(response) => {
                if response.status().is_server_error() && attempt < RETRY_ATTEMPTS {
                    sleep(Duration::from_secs(RETRY_DELAY_SECS)).await;
                    continue;
                }
                return (ServiceStatus::Down, false);
            }
            Err(error) => {
                if attempt < RETRY_ATTEMPTS {
                    tracing::debug!(
                        "Health check attempt {}/{} failed for {}: {}",
                        attempt,
                        RETRY_ATTEMPTS,
                        url,
                        error
                    );
                    sleep(Duration::from_secs(RETRY_DELAY_SECS)).await;
                    continue;
                }

                tracing::warn!(
                    "Health check failed after {} attempts for {}: {}",
                    RETRY_ATTEMPTS,
                    url,
                    error
                );
                return (ServiceStatus::Down, false);
            }
        }
    }

    (ServiceStatus::Down, false)
}
