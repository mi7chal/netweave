import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, fireEvent } from "@testing-library/svelte";
import Dashboard from "./Dashboard.svelte";

vi.mock("@/lib/router.svelte", () => ({
  router: {
    navigate: vi.fn(),
    currentPath: "/dashboard",
    params: {},
  },
}));

describe("Dashboard.svelte", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        new Response(
          JSON.stringify({
            services: [
              {
                id: "svc-1",
                device_id: "dev-1",
                device_hostname: "pve-01",
                name: "Grafana",
                base_url: "http://10.0.0.5:3000",
                health_endpoint: "/api/health",
                monitor_interval_seconds: 60,
                is_public: true,
                status: "UP",
                last_check: null,
                total_checks: 0,
                successful_checks: 0,
                uptime_percentage: 98.4,
                history: [
                  { timestamp: new Date().toISOString(), status: "UP" },
                ],
              },
              {
                id: "svc-2",
                device_id: null,
                name: "NewApp",
                base_url: "http://10.0.0.6:8080",
                health_endpoint: null,
                monitor_interval_seconds: 60,
                is_public: true,
                status: "UNKNOWN",
                last_check: null,
                total_checks: 0,
                successful_checks: 0,
                uptime_percentage: 100,
                history: [],
              },
            ],
          }),
          { status: 200 }
        )
      )
    );
  });

  it("displays 7-day uptime_percentage and dash for unchecked UNKNOWN services", async () => {
    render(Dashboard, { props: { showNavigation: false } });

    expect(await screen.findByText("Grafana")).toBeInTheDocument();
    expect(screen.getAllByText("98.4%").length).toBeGreaterThan(0);
    expect(screen.getByText("—")).toBeInTheDocument();
  });

  it("filters services by search input and switches between Cards and Table views", async () => {
    render(Dashboard, { props: { showNavigation: false } });
    expect(await screen.findByText("Grafana")).toBeInTheDocument();
    expect(screen.getByText("NewApp")).toBeInTheDocument();

    const search = screen.getByLabelText("Filter services");
    await fireEvent.input(search, { target: { value: "graf" } });
    expect(screen.getByText("Grafana")).toBeInTheDocument();
    expect(screen.queryByText("NewApp")).not.toBeInTheDocument();

    await fireEvent.click(screen.getByRole("button", { name: /table/i }));
    expect(screen.getByText("Health Check Strip")).toBeInTheDocument();
  });
});
