import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, fireEvent } from "@testing-library/svelte";
import Login from "./Login.svelte";
import { serverState } from "@/lib/api.svelte";
import { auth } from "@/lib/auth.svelte";
import { toast } from "svelte-sonner";

vi.mock("svelte-sonner", () => ({
  toast: {
    error: vi.fn(),
    success: vi.fn(),
  },
}));

vi.mock("@/lib/router.svelte", () => ({
  router: {
    navigate: vi.fn(),
    currentPath: "/login",
  },
}));

describe("Login.svelte", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    serverState.isOnline = true;
    serverState.lastError = null;
    vi.stubGlobal(
      "fetch",
      vi
        .fn()
        .mockResolvedValue(
          new Response(JSON.stringify({ oidc_enabled: false }), { status: 200 })
        )
    );
  });

  it("renders labeled username and password inputs and sign-in button", () => {
    render(Login);
    expect(screen.getByLabelText("Username")).toBeInTheDocument();
    expect(screen.getByLabelText("Password")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: /sign in/i })
    ).toBeInTheDocument();
  });

  it("displays server offline banner when serverState.isOnline is false", async () => {
    serverState.isOnline = false;
    serverState.lastError = "Could not connect to backend server.";
    vi.stubGlobal(
      "fetch",
      vi.fn().mockRejectedValue(new TypeError("Failed to fetch"))
    );

    render(Login);
    expect(await screen.findByText("Server Unreachable")).toBeInTheDocument();
    expect(
      await screen.findByRole("button", { name: /retry connection/i })
    ).toBeInTheDocument();
  });

  it("toggles password visibility when show/hide button is clicked", async () => {
    render(Login);
    const passwordInput = screen.getByPlaceholderText(
      "••••••••"
    ) as HTMLInputElement;
    expect(passwordInput.type).toBe("password");

    const toggleButton = screen.getByRole("button", { name: /show password/i });
    await fireEvent.click(toggleButton);

    expect(passwordInput.type).toBe("text");
    expect(
      screen.getByRole("button", { name: /hide password/i })
    ).toBeInTheDocument();
  });

  it("displays error message inline on failed login without firing duplicate toast", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockImplementation((url: string) => {
        if (url === "/api/auth/login") {
          return Promise.resolve(
            new Response(
              JSON.stringify({ error: "Invalid username or password" }),
              {
                status: 401,
                statusText: "Unauthorized",
              }
            )
          );
        }
        return Promise.resolve(
          new Response(JSON.stringify({ oidc_enabled: false }), { status: 200 })
        );
      })
    );
    const loginSpy = vi.spyOn(auth, "login");

    render(Login);
    const usernameInput = screen.getByLabelText("Username");
    const passwordInput = screen.getByLabelText("Password");
    const submitBtn = screen.getByRole("button", { name: /sign in/i });

    await fireEvent.input(usernameInput, { target: { value: "testuser" } });
    await fireEvent.input(passwordInput, {
      target: { value: "wrongpassword" },
    });
    await fireEvent.click(submitBtn);

    expect(
      await screen.findByText("Invalid username or password")
    ).toBeInTheDocument();
    expect(loginSpy).toHaveBeenCalledWith("testuser", "wrongpassword", {
      silent: true,
    });
    expect(toast.error).not.toHaveBeenCalled();
  });
});
