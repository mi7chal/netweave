use crate::db::CreateIpParams;
use crate::handlers::common::{parse_ip_addr, parse_ip_status_or_default, AppError, AppResult};
use crate::models::types::parse_optional_mac;
use crate::models::{AssignIpPayload, DeviceIpView, IpAddress, IpStatus, UpdateIpPayload};
use crate::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use std::str::FromStr;
use uuid::Uuid;

pub async fn assign_ip(
    State(state): State<AppState>,
    Path(device_id): Path<Uuid>,
    Json(payload): Json<AssignIpPayload>,
) -> AppResult<Json<Uuid>> {
    let ip_address = parse_ip_addr(&payload.ip_address)?;
    let mut mac_address = parse_optional_mac(&payload.mac_address);
    let status = parse_ip_status_or_default(payload.status.as_deref());

    if let Some(iface_id) = payload.interface_id {
        let iface = state
            .db
            .get_device_interface(device_id, iface_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Interface not found on this device".into()))?;
        if mac_address.is_none() {
            mac_address = iface.mac_address;
        }
    } else if mac_address.is_none() {
        mac_address = state.db.get_primary_interface_mac(device_id).await?;
    }

    let network_id = if payload.network_id == Uuid::nil() {
        state
            .db
            .find_network_for_ip(ip_address)
            .await?
            .ok_or_else(|| {
                AppError::BadRequest(format!("No configured network matches IP {}", ip_address))
            })?
    } else {
        payload.network_id
    };

    let params = CreateIpParams {
        network_id,
        device_id: Some(device_id),
        interface_id: payload.interface_id,
        ip_address,
        mac_address,
        is_static: payload.is_static,
        status,
        description: None,
    };

    let is_static = payload.is_static;
    let ip_str = ip_address.to_string();
    let mac_str = mac_address.map(|m| m.to_string());

    let ip = state.db.create_ip(params).await?;

    if is_static {
        if let Some(mac) = &mac_str {
            if let Ok(Some(hostname)) = state.db.get_device_hostname(device_id).await {
                sync_after_assign_ip(&state, mac, &ip_str, &hostname);
            }
        }
    }

    Ok(Json(ip))
}

fn sync_after_assign_ip(state: &AppState, mac: &str, ip_str: &str, hostname: &str) {
    let s = state.clone();
    let mac = mac.to_string();
    let ip_str = ip_str.to_string();
    let hostname = hostname.to_string();
    tokio::spawn(async move {
        crate::integrations::trigger_static_lease_push(&s, &mac, &ip_str, &hostname).await;
    });
}

async fn sync_after_update_ip(
    state: &AppState,
    device_id: Uuid,
    existing_ip: &DeviceIpView,
    payload: &UpdateIpPayload,
    updated_ip_address: Option<std::net::IpAddr>,
) {
    let new_is_static = payload
        .is_static
        .unwrap_or(existing_ip.is_static.unwrap_or(false));
    let target_ip = updated_ip_address
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| existing_ip.ip_address.to_string());
    let old_mac = existing_ip.mac_address.as_ref().map(|m| m.to_string());
    let target_mac = match &payload.mac_address {
        Some(m) if m.is_empty() => None,
        Some(m) => Some(m.clone()),
        None => old_mac.clone(),
    };

    let Some(mac) = target_mac.as_ref().or(old_mac.as_ref()) else {
        return;
    };

    let Ok(Some(hostname)) = state.db.get_device_hostname(device_id).await else {
        return;
    };

    let s = state.clone();
    let mac = mac.clone();
    let old_was_static = existing_ip.is_static.unwrap_or(false);
    let old_mac_c = old_mac.clone();
    let old_ip_str = existing_ip.ip_address.to_string();
    let target_ip_c = target_ip.clone();

    tokio::spawn(async move {
        if new_is_static && !old_was_static {
            crate::integrations::trigger_static_lease_push(&s, &mac, &target_ip_c, &hostname).await;
        } else if !new_is_static && old_was_static {
            crate::integrations::trigger_static_lease_delete(&s, &mac, &target_ip_c, &hostname)
                .await;
        } else if new_is_static && old_was_static {
            if let Some(ref om) = old_mac_c {
                if *om != mac || old_ip_str != target_ip_c {
                    crate::integrations::trigger_static_lease_delete(
                        &s,
                        om,
                        &old_ip_str,
                        &hostname,
                    )
                    .await;
                }
            }
            crate::integrations::trigger_static_lease_push(&s, &mac, &target_ip_c, &hostname).await;
        }
    });
}

pub async fn delete_ip_assignment(
    State(state): State<AppState>,
    Path((device_id, ip_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    let existing_ip = state
        .db
        .list_device_ips(device_id)
        .await?
        .into_iter()
        .find(|ip| ip.id == ip_id)
        .ok_or_else(|| AppError::NotFound("IP assignment not found on this device".into()))?;

    let is_static_lease =
        existing_ip.is_static.unwrap_or(false) || existing_ip.status == Some(IpStatus::Reserved);
    let mac_opt = if let Some(mac) = existing_ip.mac_address {
        Some(mac)
    } else if is_static_lease {
        state.db.get_primary_interface_mac(device_id).await?
    } else {
        None
    };

    state.db.delete_ip(ip_id).await?;

    if is_static_lease {
        if let Some(mac) = mac_opt {
            if let Ok(Some(hostname)) = state.db.get_device_hostname(device_id).await {
                let s = state.clone();
                let mac_str = mac.to_string();
                let ip_str = existing_ip.ip_address.to_string();
                tokio::spawn(async move {
                    crate::integrations::trigger_static_lease_delete(
                        &s, &mac_str, &ip_str, &hostname,
                    )
                    .await;
                });
            }
        }
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn update_ip(
    State(state): State<AppState>,
    Path((device_id, ip_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdateIpPayload>,
) -> AppResult<Json<IpAddress>> {
    let existing_ip = state
        .db
        .list_device_ips(device_id)
        .await?
        .into_iter()
        .find(|ip| ip.id == ip_id)
        .ok_or_else(|| AppError::NotFound("IP assignment not found on this device".into()))?;

    let ip_address = payload
        .ip_address
        .as_ref()
        .map(|s| parse_ip_addr(s))
        .transpose()?;

    // Support clearing mac_address to NULL on update when Some("")
    let mac_address = match payload.mac_address.as_deref() {
        Some("") => Some(None),
        Some(m) => {
            let parsed = mac_address::MacAddress::from_str(m)
                .map_err(|_| AppError::BadRequest("Invalid MAC address".into()))?;
            Some(Some(parsed))
        }
        None => None,
    };

    let status = payload
        .status
        .as_deref()
        .and_then(|s| IpStatus::from_str(s).ok());

    // Support clearing description to NULL on update when Some("")
    let description = match payload.description.as_deref() {
        Some("") => Some(None),
        Some(d) => Some(Some(d.to_string())),
        None => None,
    };

    if let Some(new_ip) = &ip_address {
        if new_ip.to_string() != existing_ip.ip_address.to_string()
            && existing_ip.network_cidr.is_some()
            && state.db.check_ip_conflict(*new_ip, ip_id).await?
        {
            return Err(AppError::Conflict(format!(
                "IP address {} is already assigned",
                new_ip
            )));
        }
    }

    let params = crate::db::UpdateIpParams {
        ip_id,
        ip_address,
        mac_address,
        is_static: payload.is_static,
        status,
        description,
    };

    let updated = state.db.update_ip(params).await?;

    sync_after_update_ip(&state, device_id, &existing_ip, &payload, ip_address).await;

    Ok(Json(updated))
}
