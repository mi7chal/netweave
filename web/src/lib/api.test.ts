import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  checkServerHealth,
  createResource,
  fetchApi,
  serverState,
} from "./api.svelte";
import { toast } from "svelte-sonner";

vi.mock("svelte-sonner", () => ({
  toast: {
    error: vi.fn(),
    success: vi.fn(),
  },
}));

describe("fetchApi", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    serverState.isOnline = true;
    serverState.lastError = null;
  });

  it("updates serverState to offline on network TypeError", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockRejectedValue(new TypeError("Failed to fetch"))
    );

    await expect(
      fetchApi("/api/unreachable", { silent: true })
    ).rejects.toThrow("Could not connect to backend server.");
    expect(serverState.isOnline).toBe(false);
    expect(serverState.lastError).toBe("Could not connect to backend server.");
  });

  it("recovers serverState to online on successful request", async () => {
    serverState.isOnline = false;
    serverState.lastError = "Prior outage";

    vi.stubGlobal(
      "fetch",
      vi
        .fn()
        .mockResolvedValue(
          new Response(JSON.stringify({ ok: true }), { status: 200 })
        )
    );

    await fetchApi("/api/recovered");
    expect(serverState.isOnline).toBe(true);
    expect(serverState.lastError).toBeNull();
  });

  it("checkServerHealth probes endpoint and updates serverState", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(new Response("{}", { status: 200 }))
    );

    const online = await checkServerHealth();
    expect(online).toBe(true);
    expect(serverState.isOnline).toBe(true);

    vi.stubGlobal(
      "fetch",
      vi.fn().mockRejectedValue(new TypeError("Network down"))
    );

    const offline = await checkServerHealth();
    expect(offline).toBe(false);
    expect(serverState.isOnline).toBe(false);
  });

  it("returns parsed JSON on success", async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValue(
        new Response(JSON.stringify({ ok: true }), { status: 200 })
      );
    vi.stubGlobal("fetch", fetchMock);

    const result = await fetchApi<{ ok: boolean }>("/api/ok");
    expect(result).toEqual({ ok: true });
    expect(fetchMock).toHaveBeenCalledWith("/api/ok", expect.any(Object));
  });

  it("sets Content-Type to application/json when body is provided", async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValue(
        new Response(JSON.stringify({ saved: true }), { status: 200 })
      );
    vi.stubGlobal("fetch", fetchMock);

    await fetchApi("/api/save", {
      method: "POST",
      body: JSON.stringify({ name: "srv" }),
    });

    const callArgs = fetchMock.mock.calls[0];
    const headers = callArgs[1].headers;
    expect(headers.get("Content-Type")).toBe("application/json");
  });

  it("returns empty object for 202 and 204 responses", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(new Response(null, { status: 204 }))
    );

    const result = await fetchApi<Record<string, never>>("/api/no-content");
    expect(result).toEqual({});
  });

  it("emits single toast error and throws on bad response", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        new Response(JSON.stringify({ error: "Invalid hostname" }), {
          status: 400,
          statusText: "Bad Request",
        })
      )
    );

    await expect(fetchApi("/api/fail")).rejects.toThrow("Invalid hostname");
    expect(toast.error).toHaveBeenCalledTimes(1);
    expect(toast.error).toHaveBeenCalledWith("Invalid hostname");
  });

  it("suppresses toast error when silent: true", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        new Response(JSON.stringify({ error: "Silent error" }), {
          status: 401,
          statusText: "Unauthorized",
        })
      )
    );

    await expect(fetchApi("/api/fail", { silent: true })).rejects.toThrow(
      "Silent error"
    );
    expect(toast.error).not.toHaveBeenCalled();
  });

  it("keeps serverState online on HTTP 500 but marks offline on HTTP 503", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        new Response(JSON.stringify({ error: "Endpoint failure" }), {
          status: 500,
          statusText: "Internal Server Error",
        })
      )
    );

    await expect(fetchApi("/api/boom", { silent: true })).rejects.toThrow(
      "Endpoint failure"
    );
    expect(serverState.isOnline).toBe(true);

    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        new Response(JSON.stringify({ error: "Service unavailable" }), {
          status: 503,
          statusText: "Service Unavailable",
        })
      )
    );

    await expect(fetchApi("/api/down", { silent: true })).rejects.toThrow(
      "Service unavailable"
    );
    expect(serverState.isOnline).toBe(false);
  });

  it("createResource ignores stale out-of-order responses", async () => {
    let resolveFirst!: (res: Response) => void;
    let resolveSecond!: (res: Response) => void;
    const firstPromise = new Promise<Response>((r) => (resolveFirst = r));
    const secondPromise = new Promise<Response>((r) => (resolveSecond = r));

    let current = "/api/devices/1";
    const fetchMock = vi
      .fn()
      .mockReturnValueOnce(firstPromise)
      .mockReturnValueOnce(secondPromise);
    vi.stubGlobal("fetch", fetchMock);

    const res = createResource<{ id: string }>(() => current);
    current = "/api/devices/2";
    const secondLoad = res.reload(true);

    resolveSecond(new Response(JSON.stringify({ id: "2" }), { status: 200 }));
    await secondLoad;
    expect(res.data).toEqual({ id: "2" });

    resolveFirst(new Response(JSON.stringify({ id: "1" }), { status: 200 }));
    await Promise.resolve();
    await Promise.resolve();
    expect(res.data).toEqual({ id: "2" });
  });
});
