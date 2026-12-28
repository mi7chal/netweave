import { describe, it, expect } from "vitest";
import {
  cn,
  compareIpv4,
  ipv4ToNumber,
  resolveIconUrl,
  isIpInCidr,
  cidrTotalHosts,
  cleanString,
  cleanNumber,
} from "./utils";

describe("utils", () => {
  describe("cn", () => {
    it("merges classes and handles conditional classes", () => {
      const isHidden = false;
      expect(cn("px-2 py-1", "bg-black", isHidden && "hidden")).toBe(
        "px-2 py-1 bg-black"
      );
      expect(cn("p-2", "p-4")).toBe("p-4");
    });
  });

  describe("ipv4ToNumber", () => {
    it("parses valid IPv4 correctly", () => {
      expect(ipv4ToNumber("0.0.0.0")).toBe(0);
      expect(ipv4ToNumber("0.0.0.1")).toBe(1);
      expect(ipv4ToNumber("192.168.1.1")).toBe(
        192 * 256 * 256 * 256 + 168 * 256 * 256 + 1 * 256 + 1
      );
    });

    it("returns Infinity for invalid IPs or non-IPv4", () => {
      expect(ipv4ToNumber(null)).toBe(Infinity);
      expect(ipv4ToNumber(undefined)).toBe(Infinity);
      expect(ipv4ToNumber("")).toBe(Infinity);
      expect(ipv4ToNumber("fe80::1")).toBe(Infinity);
      expect(ipv4ToNumber("192.168.1")).toBe(Infinity);
      expect(ipv4ToNumber("192.168.1.999")).toBe(Infinity);
      expect(ipv4ToNumber("invalid")).toBe(Infinity);
    });
  });

  describe("compareIpv4", () => {
    it("sorts IPv4 addresses numerically by octets", () => {
      const ips = [
        "192.168.1.100",
        "192.168.1.2",
        "10.0.0.1",
        "192.168.1.10",
        "192.168.1.1",
      ];
      ips.sort(compareIpv4);
      expect(ips).toEqual([
        "10.0.0.1",
        "192.168.1.1",
        "192.168.1.2",
        "192.168.1.10",
        "192.168.1.100",
      ]);
    });

    it("places null/invalid IPs at the end", () => {
      const ips = ["192.168.1.1", null, "10.0.0.1", undefined, ""];
      ips.sort(compareIpv4);
      expect(ips[0]).toBe("10.0.0.1");
      expect(ips[1]).toBe("192.168.1.1");
    });
  });

  describe("resolveIconUrl", () => {
    it("returns null for empty or null inputs", () => {
      expect(resolveIconUrl(null)).toBeNull();
      expect(resolveIconUrl(undefined)).toBeNull();
      expect(resolveIconUrl("")).toBeNull();
      expect(resolveIconUrl("   ")).toBeNull();
    });

    it("returns direct URLs untouched", () => {
      expect(resolveIconUrl("https://example.com/logo.png")).toBe(
        "https://example.com/logo.png"
      );
      expect(resolveIconUrl("http://localhost:8080/icon.svg")).toBe(
        "http://localhost:8080/icon.svg"
      );
      expect(resolveIconUrl("/local/icon.svg")).toBe("/local/icon.svg");
      expect(resolveIconUrl("data:image/svg+xml;base64,123")).toBe(
        "data:image/svg+xml;base64,123"
      );
    });

    it("resolves slugs to selfh.st CDN svg URLs", () => {
      expect(resolveIconUrl("plex")).toBe(
        "https://cdn.jsdelivr.net/gh/selfhst/icons/svg/plex.svg"
      );
      expect(resolveIconUrl("adguard-home")).toBe(
        "https://cdn.jsdelivr.net/gh/selfhst/icons/svg/adguard-home.svg"
      );
      expect(resolveIconUrl("PROXMOX.svg")).toBe(
        "https://cdn.jsdelivr.net/gh/selfhst/icons/svg/proxmox.svg"
      );
      expect(resolveIconUrl("jellyfin.png")).toBe(
        "https://cdn.jsdelivr.net/gh/selfhst/icons/svg/jellyfin.svg"
      );
    });
  });

  describe("isIpInCidr", () => {
    it("returns true when IP is inside CIDR block", () => {
      expect(isIpInCidr("192.168.1.1", "192.168.1.0/24")).toBe(true);
      expect(isIpInCidr("192.168.1.254", "192.168.1.0/24")).toBe(true);
      expect(isIpInCidr("10.0.5.23", "10.0.0.0/16")).toBe(true);
      expect(isIpInCidr("10.0.0.1", "10.0.0.1/32")).toBe(true);
    });

    it("returns false when IP is outside CIDR block", () => {
      expect(isIpInCidr("192.168.2.1", "192.168.1.0/24")).toBe(false);
      expect(isIpInCidr("10.1.0.1", "10.0.0.0/16")).toBe(false);
      expect(isIpInCidr("10.0.0.2", "10.0.0.1/32")).toBe(false);
    });

    it("handles invalid or missing inputs gracefully", () => {
      expect(isIpInCidr(null, "192.168.1.0/24")).toBe(false);
      expect(isIpInCidr("192.168.1.1", null)).toBe(false);
      expect(isIpInCidr("invalid", "192.168.1.0/24")).toBe(false);
      expect(isIpInCidr("192.168.1.1", "invalid")).toBe(false);
      expect(isIpInCidr("192.168.1.1", "192.168.1.0/99")).toBe(false);
    });
  });

  describe("cidrTotalHosts", () => {
    it("calculates usable host counts for standard subnets", () => {
      expect(cidrTotalHosts("192.168.1.0/24")).toBe(254);
      expect(cidrTotalHosts("10.0.0.0/16")).toBe(65534);
      expect(cidrTotalHosts("192.168.1.0/28")).toBe(14);
      expect(cidrTotalHosts("192.168.1.0/30")).toBe(2);
      expect(cidrTotalHosts("192.168.1.1/31")).toBe(2);
      expect(cidrTotalHosts("192.168.1.1/32")).toBe(1);
    });

    it("returns 0 for invalid CIDR", () => {
      expect(cidrTotalHosts(null)).toBe(0);
      expect(cidrTotalHosts("")).toBe(0);
      expect(cidrTotalHosts("invalid")).toBe(0);
      expect(cidrTotalHosts("192.168.1.0/35")).toBe(0);
    });
  });

  describe("cleanString & cleanNumber", () => {
    it("cleans strings", () => {
      expect(cleanString(null)).toBeNull();
      expect(cleanString(undefined)).toBeNull();
      expect(cleanString("   ")).toBeNull();
      expect(cleanString(" hello ")).toBe("hello");
      expect(cleanString(123)).toBe("123");
    });

    it("cleans numbers", () => {
      expect(cleanNumber(null)).toBeNull();
      expect(cleanNumber(undefined)).toBeNull();
      expect(cleanNumber("")).toBeNull();
      expect(cleanNumber("  ")).toBeNull();
      expect(cleanNumber("not a number")).toBeNull();
      expect(cleanNumber("42")).toBe(42);
      expect(cleanNumber(0)).toBe(0);
      expect(cleanNumber(3.5)).toBe(3.5);
    });
  });
});
