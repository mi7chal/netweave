import { type ClassValue, clsx } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}

/**
 * Parses an IPv4 address into a numerical value for sorting.
 * Returns Infinity for invalid or missing IPs so they sort to the end.
 */
export function ipv4ToNumber(ip?: string | null): number {
  if (!ip) return Infinity;
  const trimmed = ip.trim();
  if (trimmed.includes(":") || !trimmed.includes(".")) return Infinity;

  const parts = trimmed.split(".");
  if (parts.length !== 4) return Infinity;

  let total = 0;
  for (const part of parts) {
    const num = Number(part);
    if (isNaN(num) || num < 0 || num > 255 || part.length === 0) {
      return Infinity;
    }
    total = total * 256 + num;
  }
  return total;
}

/**
 * Compares two IPv4 addresses by their octets in ascending order.
 */
export function compareIpv4(a?: string | null, b?: string | null): number {
  const numA = ipv4ToNumber(a);
  const numB = ipv4ToNumber(b);

  if (numA === Infinity && numB === Infinity) {
    return (a || "").localeCompare(b || "");
  }
  return numA - numB;
}

/**
 * Common homelab application names to canonical selfh.st icon slugs.
 */
export const HOMELAB_ICON_MAP: Record<string, string> = {
  adguard: "adguard-home",
  "adguard home": "adguard-home",
  adguardhome: "adguard-home",
  proxmox: "proxmox",
  "proxmox ve": "proxmox",
  pve: "proxmox",
  truenas: "truenas-scale",
  "truenas scale": "truenas-scale",
  "truenas core": "truenas-core",
  "home assistant": "home-assistant",
  homeassistant: "home-assistant",
  hass: "home-assistant",
  "pi-hole": "pi-hole",
  pihole: "pi-hole",
  plex: "plex",
  jellyfin: "jellyfin",
  grafana: "grafana",
  prometheus: "prometheus",
  portainer: "portainer",
  "uptime kuma": "uptime-kuma",
  uptimekuma: "uptime-kuma",
  wireguard: "wireguard",
  tailscale: "tailscale",
  nextcloud: "nextcloud",
  vaultwarden: "vaultwarden",
  bitwarden: "bitwarden",
  traefik: "traefik",
  nginx: "nginx-proxy-manager",
  caddy: "caddy",
  synology: "synology",
  unifi: "unifi",
  omada: "tp-link",
  pfsense: "pfsense",
  opnsense: "opnsense",
  authentik: "authentik",
  authelia: "authelia",
  emby: "emby",
  sonarr: "sonarr",
  radarr: "radarr",
  lidarr: "lidarr",
  prowlarr: "prowlarr",
  qbittorrent: "qbittorrent",
  transmission: "transmission",
  paperless: "paperless-ngx",
  "paperless-ngx": "paperless-ngx",
  netdata: "netdata",
};

/**
 * Resolves an icon URL, slug, or service name to a CDN URL or the original URL.
 * Slugs and common homelab service names are resolved to selfh.st/icons CDN:
 * https://cdn.jsdelivr.net/gh/selfhst/icons/svg/{slug}.svg
 */
export function resolveIconUrl(
  iconUrlOrSlug?: string | null,
  fallbackName?: string | null
): string | null {
  const query = (iconUrlOrSlug || fallbackName || "").trim();
  if (!query) return null;

  if (
    query.startsWith("http://") ||
    query.startsWith("https://") ||
    query.startsWith("data:") ||
    query.startsWith("/")
  ) {
    return query;
  }

  const normalized = query
    .toLowerCase()
    .replace(/\.(svg|png|webp|ico|jpg|jpeg)$/, "");

  // Match known alias or use direct slug
  const slug = HOMELAB_ICON_MAP[normalized] || normalized.replace(/\s+/g, "-");

  return `https://cdn.jsdelivr.net/gh/selfhst/icons/svg/${slug}.svg`;
}

/**
 * Checks if an IPv4 address is contained within an IPv4 CIDR range (e.g. 192.168.1.50 in 192.168.1.0/24).
 */
export function isIpInCidr(ip?: string | null, cidr?: string | null): boolean {
  if (!ip || !cidr || !cidr.includes("/")) return false;
  const [rangeIp, prefixStr] = cidr.split("/");
  const prefix = parseInt(prefixStr, 10);
  if (isNaN(prefix) || prefix < 0 || prefix > 32) return false;

  const ipNum = ipv4ToNumber(ip);
  const rangeNum = ipv4ToNumber(rangeIp);
  if (ipNum === Infinity || rangeNum === Infinity) return false;

  const mask = prefix === 0 ? 0 : (0xffffffff << (32 - prefix)) >>> 0;
  return (ipNum & mask) === (rangeNum & mask);
}

/**
 * Returns the total number of usable host IP addresses for an IPv4 CIDR.
 */
export function cidrTotalHosts(cidr?: string | null): number {
  if (!cidr || !cidr.includes("/")) return 0;
  const [, prefixStr] = cidr.split("/");
  const prefix = parseInt(prefixStr, 10);
  if (isNaN(prefix) || prefix < 0 || prefix > 32) return 0;
  if (prefix === 32) return 1;
  if (prefix === 31) return 2;
  return Math.pow(2, 32 - prefix) - 2;
}

/**
 * Safely converts an optional or unknown value to a trimmed string or null.
 */
export function cleanString(val: unknown): string | null {
  if (val === null || val === undefined) return null;
  const str = String(val).trim();
  return str.length > 0 ? str : null;
}

/**
 * Safely converts an optional or unknown value to a finite number or null.
 */
export function cleanNumber(val: unknown): number | null {
  if (val === null || val === undefined) return null;
  if (typeof val === "string" && val.trim() === "") return null;
  const num = Number(val);
  return Number.isFinite(num) ? num : null;
}
