use serde::{Deserialize, Serialize};
use std::str::FromStr;
use strum::{Display, EnumString, IntoStaticStr};

#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    sqlx::Type,
    Display,
    IntoStaticStr,
)]
#[sqlx(type_name = "varchar", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DeviceType {
    #[strum(serialize = "PHYSICAL", to_string = "Physical")]
    Physical,
    #[strum(serialize = "VM", to_string = "Vm")]
    Vm,
    #[strum(serialize = "LXC", to_string = "Lxc")]
    Lxc,
    #[strum(serialize = "CONTAINER", to_string = "Container")]
    Container,
    #[strum(serialize = "SWITCH", to_string = "Switch")]
    Switch,
    #[strum(serialize = "AP", to_string = "Ap")]
    Ap,
    #[strum(serialize = "ROUTER", to_string = "Router")]
    Router,
    #[default]
    #[strum(serialize = "OTHER", to_string = "Other")]
    Other,
}

impl DeviceType {
    pub fn as_str(&self) -> &'static str {
        (*self).into()
    }
}

impl From<&str> for DeviceType {
    fn from(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "PHYSICAL" => Self::Physical,
            "VM" => Self::Vm,
            "LXC" => Self::Lxc,
            "CONTAINER" => Self::Container,
            "SWITCH" => Self::Switch,
            "AP" => Self::Ap,
            "ROUTER" => Self::Router,
            "OTHER" => Self::Other,
            _ => Self::Physical,
        }
    }
}

impl FromStr for DeviceType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(s))
    }
}

#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    sqlx::Type,
    Display,
    EnumString,
    IntoStaticStr,
)]
#[sqlx(type_name = "varchar", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(ascii_case_insensitive)]
pub enum IpStatus {
    #[default]
    #[strum(serialize = "ACTIVE", to_string = "Active")]
    Active,
    #[strum(serialize = "RESERVED", to_string = "Reserved")]
    Reserved,
    #[strum(serialize = "DHCP", to_string = "Dhcp")]
    Dhcp,
    #[strum(serialize = "DEPRECATED", to_string = "Deprecated")]
    Deprecated,
    #[strum(serialize = "FREE", to_string = "Free")]
    Free,
}

impl IpStatus {
    pub fn parse_or_default(s: Option<&str>) -> Self {
        s.and_then(|val| val.parse().ok()).unwrap_or_default()
    }

    pub fn as_str(&self) -> &'static str {
        (*self).into()
    }
}

/// Parse an optional MAC address string, treating empty strings as None.
pub fn parse_optional_mac(s: &Option<String>) -> Option<mac_address::MacAddress> {
    s.as_ref()
        .filter(|m| !m.is_empty())
        .and_then(|m| mac_address::MacAddress::from_str(m).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_type_from_str_known_variants() {
        assert_eq!(DeviceType::from("PHYSICAL"), DeviceType::Physical);
        assert_eq!(DeviceType::from("VM"), DeviceType::Vm);
        assert_eq!(DeviceType::from("LXC"), DeviceType::Lxc);
        assert_eq!(DeviceType::from("CONTAINER"), DeviceType::Container);
        assert_eq!(DeviceType::from("SWITCH"), DeviceType::Switch);
        assert_eq!(DeviceType::from("AP"), DeviceType::Ap);
        assert_eq!(DeviceType::from("ROUTER"), DeviceType::Router);
    }

    #[test]
    fn device_type_unknown_falls_back_to_physical() {
        assert_eq!(DeviceType::from("UNKNOWN"), DeviceType::Physical);
        assert_eq!(DeviceType::from(""), DeviceType::Physical);
        assert_eq!(DeviceType::from("random"), DeviceType::Physical);
    }

    #[test]
    fn device_type_default_is_other() {
        assert_eq!(DeviceType::default(), DeviceType::Other);
    }

    #[test]
    fn device_type_display() {
        assert_eq!(DeviceType::Physical.to_string(), "Physical");
        assert_eq!(DeviceType::Router.to_string(), "Router");
    }

    #[test]
    fn device_type_serde_roundtrip() {
        let dt = DeviceType::Physical;
        let json = serde_json::to_string(&dt).unwrap();
        let parsed: DeviceType = serde_json::from_str(&json).unwrap();
        assert_eq!(dt, parsed);
    }

    #[test]
    fn ip_status_default_is_active() {
        assert_eq!(IpStatus::default(), IpStatus::Active);
    }

    #[test]
    fn ip_status_display() {
        assert_eq!(IpStatus::Active.to_string(), "Active");
        assert_eq!(IpStatus::Dhcp.to_string(), "Dhcp");
        assert_eq!(IpStatus::Free.to_string(), "Free");
    }

    #[test]
    fn ip_status_serde_roundtrip() {
        for status in [
            IpStatus::Active,
            IpStatus::Reserved,
            IpStatus::Dhcp,
            IpStatus::Deprecated,
            IpStatus::Free,
        ] {
            let json = serde_json::to_string(&status).unwrap();
            let parsed: IpStatus = serde_json::from_str(&json).unwrap();
            assert_eq!(status, parsed);
        }
    }
}
