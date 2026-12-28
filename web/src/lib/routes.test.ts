import { describe, it, expect } from "vitest";
import { routes, navGroups, getRouteTitle } from "./routes";

describe("routes registry", () => {
  it("defines core navigation routes", () => {
    expect(routes.some((r) => r.path === "/dashboard")).toBe(true);
    expect(routes.some((r) => r.path === "/devices")).toBe(true);
    expect(routes.some((r) => r.path === "/networks")).toBe(true);
    expect(routes.some((r) => r.path === "/services")).toBe(true);
    expect(routes.some((r) => r.path === "/integrations")).toBe(true);
    expect(routes.some((r) => r.path === "/users")).toBe(true);
    expect(routes.some((r) => r.path === "/settings")).toBe(true);
  });

  it("contains navigation groups", () => {
    expect(navGroups.map((g) => g.label)).toEqual([
      "Overview",
      "Infrastructure",
      "Operations",
      "Management",
    ]);
  });

  it("resolves route titles accurately", () => {
    expect(getRouteTitle("/dashboard")).toBe("Dashboard");
    expect(getRouteTitle("/devices")).toBe("Devices");
    expect(getRouteTitle("/devices/dev-123")).toBe("Device Details");
    expect(getRouteTitle("/networks")).toBe("Networks");
    expect(getRouteTitle("/services")).toBe("Services");
    expect(getRouteTitle("/integrations")).toBe("Integrations");
    expect(getRouteTitle("/users")).toBe("Users");
    expect(getRouteTitle("/settings")).toBe("Settings");
    expect(getRouteTitle("/unknown-page")).toBe("NetWeave");
  });
});
