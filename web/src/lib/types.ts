export type ServiceStatus = "UP" | "DOWN" | "UNKNOWN" | "MAINTENANCE";

export interface ServiceCheckHistory {
  timestamp: string;
  status: "UP" | "DOWN" | "UNKNOWN";
}

export interface Service {
  id: string;
  device_id: string | null;
  device_hostname?: string | null;
  name: string;
  base_url: string;
  health_endpoint: string | null;
  monitor_interval_seconds: number;
  is_public: boolean;
  status: ServiceStatus;
  last_check: string | null;
  total_checks: number;
  successful_checks: number;
  uptime_percentage: number;
  icon_url?: string | null;
  history?: ServiceCheckHistory[];
}

export interface DashboardResponse {
  services: Service[];
}

export interface CreateServicePayload {
  name: string;
  base_url: string;
  device_id?: string | null;
  health_endpoint?: string | null;
  is_public: boolean;
  icon_url?: string | null;
  monitor_interval_seconds?: number;
}

export const DeviceType = {
  Physical: "PHYSICAL",
  Vm: "VM",
  Lxc: "LXC",
  Container: "CONTAINER",
  Switch: "SWITCH",
  Ap: "AP",
  Router: "ROUTER",
  Other: "OTHER",
} as const;
export type DeviceType = (typeof DeviceType)[keyof typeof DeviceType];

export const IpStatus = {
  Active: "ACTIVE",
  Reserved: "RESERVED",
  Dhcp: "DHCP",
  Deprecated: "DEPRECATED",
  Free: "FREE",
} as const;
export type IpStatus = (typeof IpStatus)[keyof typeof IpStatus];

export interface Interface {
  id: string;
  device_id: string;
  name: string;
  mac_address: string | null;
  interface_type: string | null;
}

export interface IpAddress {
  id: string;
  network_id: string;
  interface_id: string | null;
  ip_address: string;
  mac_address: string | null;
  status: IpStatus;
  description: string | null;
  is_static: boolean;
}

export interface InterfaceWithIps extends Interface {
  ips: IpAddress[];
}

export interface DeviceListView {
  id: string;
  parent_device_id?: string | null;
  hostname: string;
  device_type: DeviceType;
  os_info: string | null;
  cpu_cores?: number | null;
  ram_gb?: number | null;
  storage_gb?: number | null;
  created_at: string;
  primary_ip: string | null;
  mac_address: string | null;
  is_static: boolean | null;
}

export interface DeviceDetails {
  id: string;
  parent_device_id: string | null;
  hostname: string;
  device_type: DeviceType;
  cpu_cores: number | null;
  ram_gb: number | null;
  storage_gb: number | null;
  os_info: string | null;
  created_at: string;
  interfaces: InterfaceWithIps[];
  services: Service[];
}

export interface CreateDevicePayload {
  parent_device_id?: string | null;
  hostname: string;
  device_type: DeviceType;
  os_info?: string;
  cpu_cores?: number;
  ram_gb?: number;
  storage_gb?: number;
  mac_address?: string;
  ip_address?: string;
}

export interface Network {
  id: string;
  name: string;
  cidr: string;
  vlan_id?: number | null;
  gateway?: string | null;
  dns_servers?: string[] | null;
  description?: string | null;
  assigned_ip_count?: number;
}

export interface NetworkIpView {
  id: string;
  ip_address: string;
  device_id?: string | null;
  device_hostname?: string | null;
  interface_name?: string | null;
  mac_address?: string | null;
  status: IpStatus;
  description?: string | null;
}

export interface CreateNetworkPayload {
  name: string;
  cidr: string;
  vlan_id?: number | null;
  gateway?: string | null;
  dns_servers?: string[] | null;
  description?: string | null;
}

export type UpdateNetworkPayload = Partial<CreateNetworkPayload>;

export interface Integration {
  id: string;
  name: string;
  provider_type: string;
  status: string;
  last_sync_at: string | null;
}

export const UserRole = {
  Admin: "ADMIN",
  Viewer: "VIEWER",
} as const;
export type UserRole = (typeof UserRole)[keyof typeof UserRole];

export interface User {
  id: string;
  username: string;
  email: string;
  auth_subject_id?: string | null;
  role: UserRole;
  is_active: boolean;
  created_at: string;
}

export interface CreateUserPayload {
  username: string;
  email: string;
  role: UserRole;
  password?: string;
  is_active: boolean;
}

export type UpdateUserPayload = Partial<CreateUserPayload>;

export interface AuthUser {
  id: string;
  username: string;
  role: UserRole;
  oidc_linked?: boolean;
}

export type SettingsResponse = Record<string, string>;
