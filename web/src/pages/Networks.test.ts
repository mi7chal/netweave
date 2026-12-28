import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/svelte";
import Networks from "./Networks.svelte";

vi.mock("@/lib/router.svelte", () => ({
  router: {
    navigate: vi.fn(),
    currentPath: "/networks",
    params: {},
  },
}));

describe("Networks.svelte", () => {
  let fetchMock: ReturnType<typeof vi.fn>;

  beforeEach(() => {
    vi.clearAllMocks();
    fetchMock = vi
      .fn()
      .mockImplementation((url: string, init?: RequestInit) => {
        if (
          url === "/api/networks" &&
          (!init || !init.method || init.method === "GET")
        ) {
          return Promise.resolve(
            new Response(
              JSON.stringify([
                {
                  id: "net-1",
                  name: "Home LAN",
                  cidr: "192.168.1.0/24",
                  vlan_id: 10,
                  gateway: "192.168.1.1",
                  dns_servers: ["1.1.1.1"],
                  description: "Primary LAN",
                  assigned_ip_count: 12,
                },
              ]),
              { status: 200 }
            )
          );
        }
        return Promise.resolve(
          new Response(JSON.stringify("net-2"), { status: 200 })
        );
      });
    vi.stubGlobal("fetch", fetchMock);
  });

  it("displays assigned_ip_count on collapsed subnet rows", async () => {
    render(Networks);
    expect(await screen.findByText("Home LAN")).toBeInTheDocument();
    expect(screen.getByText("12 assigned")).toBeInTheDocument();
  });

  it("submits dns_servers array when creating a network", async () => {
    render(Networks);
    expect(await screen.findByText("Home LAN")).toBeInTheDocument();

    await fireEvent.click(screen.getByRole("button", { name: /add network/i }));
    await fireEvent.input(screen.getByLabelText(/Network Name/i), {
      target: { value: "IoT VLAN" },
    });
    await fireEvent.input(screen.getByLabelText(/Subnet CIDR/i), {
      target: { value: "10.10.20.0/24" },
    });
    await fireEvent.input(screen.getByLabelText(/DNS Servers/i), {
      target: { value: "1.1.1.1, 8.8.8.8" },
    });
    await fireEvent.click(screen.getByRole("button", { name: /^create$/i }));

    await waitFor(() => {
      const postCall = fetchMock.mock.calls.find(
        ([url, init]) => url === "/api/networks" && init?.method === "POST"
      );
      expect(postCall).toBeTruthy();
      const body = JSON.parse(postCall![1].body as string);
      expect(body.dns_servers).toEqual(["1.1.1.1", "8.8.8.8"]);
    });
  });
});
