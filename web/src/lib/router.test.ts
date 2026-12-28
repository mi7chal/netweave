import { describe, it, expect } from "vitest";
import { matchPath, createRouter } from "./router.svelte";

describe("router", () => {
  describe("matchPath", () => {
    it("matches exact paths", () => {
      expect(matchPath("/dashboard", "/dashboard")).toEqual({
        matches: true,
        params: {},
      });
      expect(matchPath("/dashboard", "/status")).toEqual({
        matches: false,
        params: {},
      });
    });

    it("extracts path parameters", () => {
      const match = matchPath("/devices/:id", "/devices/dev-123");
      expect(match).toEqual({
        matches: true,
        params: { id: "dev-123" },
      });
    });

    it("rejects non-matching lengths", () => {
      expect(matchPath("/devices/:id", "/devices")).toEqual({
        matches: false,
        params: {},
      });
      expect(matchPath("/devices", "/devices/123/sub")).toEqual({
        matches: false,
        params: {},
      });
    });
  });

  describe("createRouter", () => {
    it("initializes with current location and allows navigation", () => {
      const r = createRouter();
      expect(typeof r.currentPath).toBe("string");

      r.navigate("/devices");
      expect(r.currentPath).toBe("/devices");

      r.setParams({ id: "99" });
      expect(r.params).toEqual({ id: "99" });
    });
  });
});
