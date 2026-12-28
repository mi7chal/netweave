import { fetchApi } from "./api.svelte";
import type { AuthUser } from "./types";

export interface AuthState {
  readonly user: AuthUser | null;
  readonly loading: boolean;
  readonly isInitialized: boolean;
  readonly isAuthenticated: boolean;
  readonly isAdmin: boolean;
  readonly isViewer: boolean;
  init: () => Promise<void>;
  login: (
    username: string,
    password: string,
    options?: { silent?: boolean }
  ) => Promise<void>;
  logout: () => Promise<void>;
  changePassword: (
    newPassword: string,
    currentPassword?: string
  ) => Promise<void>;
}

export function createAuth(): AuthState {
  let user = $state<AuthUser | null>(null);
  let loading = $state<boolean>(true);
  let isInitialized = $state<boolean>(false);

  async function init(): Promise<void> {
    loading = true;
    try {
      const data = await fetchApi<AuthUser>("/api/auth/me", { silent: true });
      user = data;
    } catch {
      user = null;
    } finally {
      loading = false;
      isInitialized = true;
    }
  }

  async function login(
    username: string,
    password: string,
    options?: { silent?: boolean }
  ): Promise<void> {
    await fetchApi("/api/auth/login", {
      method: "POST",
      body: JSON.stringify({ username, password }),
      silent: options?.silent,
    });
    await init();
  }

  async function logout(): Promise<void> {
    try {
      await fetchApi("/api/auth/logout", {
        method: "POST",
        silent: true,
      });
    } catch {
      // ignore
    } finally {
      user = null;
    }
  }

  async function changePassword(
    newPassword: string,
    currentPassword?: string
  ): Promise<void> {
    await fetchApi("/api/auth/change-password", {
      method: "POST",
      body: JSON.stringify({
        new_password: newPassword,
        current_password: currentPassword,
      }),
    });
  }

  return {
    get user() {
      return user;
    },
    get loading() {
      return loading;
    },
    get isInitialized() {
      return isInitialized;
    },
    get isAuthenticated() {
      return !!user;
    },
    get isAdmin() {
      return user?.role === "ADMIN";
    },
    get isViewer() {
      return user?.role === "VIEWER";
    },
    init,
    login,
    logout,
    changePassword,
  };
}

export const auth = createAuth();
