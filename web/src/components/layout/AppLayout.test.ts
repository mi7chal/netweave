import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/svelte";
import AppLayout from "./AppLayout.svelte";
import { toast } from "svelte-sonner";

const mockAuth = vi.hoisted(() => ({
  user: {
    id: "user-1",
    username: "admin",
    role: "ADMIN",
    oidc_linked: false,
  } as {
    id: string;
    username: string;
    role: "ADMIN" | "VIEWER";
    oidc_linked?: boolean;
  } | null,
  isAuthenticated: true,
  isAdmin: true,
  isViewer: false,
  init: vi.fn(),
  logout: vi.fn(),
  changePassword: vi.fn(),
}));

vi.mock("@/lib/auth.svelte", () => ({
  auth: mockAuth,
}));

vi.mock("@/lib/router.svelte", () => ({
  router: {
    navigate: vi.fn(),
    currentPath: "/dashboard",
    params: {},
  },
}));

vi.mock("svelte-sonner", () => ({
  toast: {
    success: vi.fn(),
    info: vi.fn(),
    error: vi.fn(),
  },
}));

describe("AppLayout.svelte SSO linking", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.history.replaceState({}, "", "/dashboard");
    mockAuth.user = {
      id: "user-1",
      username: "admin",
      role: "ADMIN",
      oidc_linked: false,
    };
    mockAuth.isAuthenticated = true;
    vi.stubGlobal(
      "fetch",
      vi
        .fn()
        .mockResolvedValue(
          new Response(JSON.stringify({ oidc_enabled: true }), { status: 200 })
        )
    );
  });

  it("shows Link SSO anchor when OIDC is enabled and user is not linked", async () => {
    render(AppLayout, { props: { showNavigation: true } });

    const link = await screen.findByRole("link", { name: /link sso/i });
    expect(link).toHaveAttribute("href", "/api/auth/link");
    expect(screen.queryByText("SSO linked")).not.toBeInTheDocument();
  });

  it("shows SSO linked indicator when user is already linked", async () => {
    mockAuth.user = {
      id: "user-1",
      username: "admin",
      role: "ADMIN",
      oidc_linked: true,
    };

    render(AppLayout, { props: { showNavigation: true } });

    expect(await screen.findByText("SSO linked")).toBeInTheDocument();
    expect(
      screen.queryByRole("link", { name: /link sso/i })
    ).not.toBeInTheDocument();
  });

  it("hides SSO controls when OIDC is disabled", async () => {
    vi.stubGlobal(
      "fetch",
      vi
        .fn()
        .mockResolvedValue(
          new Response(JSON.stringify({ oidc_enabled: false }), { status: 200 })
        )
    );

    render(AppLayout, { props: { showNavigation: true } });

    await waitFor(() => {
      expect(fetch).toHaveBeenCalledWith(
        "/api/auth/check-oidc",
        expect.anything()
      );
    });
    expect(
      screen.queryByRole("link", { name: /link sso/i })
    ).not.toBeInTheDocument();
    expect(screen.queryByText("SSO linked")).not.toBeInTheDocument();
  });

  it("shows toast and cleans query param on sso=linked", async () => {
    window.history.replaceState({}, "", "/dashboard?sso=linked");

    render(AppLayout, { props: { showNavigation: true } });

    await waitFor(() => {
      expect(toast.success).toHaveBeenCalledWith(
        "SSO account linked successfully."
      );
      expect(mockAuth.init).toHaveBeenCalled();
    });
    expect(window.location.search).toBe("");
  });

  it("shows error toast on sso=in_use", async () => {
    window.history.replaceState({}, "", "/dashboard?sso=in_use");

    render(AppLayout, { props: { showNavigation: true } });

    await waitFor(() => {
      expect(toast.error).toHaveBeenCalledWith(
        "That SSO account is already linked to another user."
      );
    });
    expect(window.location.search).toBe("");
  });
});
