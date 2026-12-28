import { toast } from "svelte-sonner";
import { onDestroy } from "svelte";

export interface FetchApiOptions extends RequestInit {
  silent?: boolean;
}

export interface ServerState {
  isOnline: boolean;
  lastError: string | null;
  isChecking: boolean;
}

export const serverState = $state<ServerState>({
  isOnline: true,
  lastError: null,
  isChecking: false,
});

export async function checkServerHealth(): Promise<boolean> {
  serverState.isChecking = true;
  try {
    const res = await fetch("/api/settings/public", { cache: "no-store" });
    if (res.ok) {
      serverState.isOnline = true;
      serverState.lastError = null;
      return true;
    }
    serverState.isOnline = false;
    serverState.lastError = `Server returned HTTP ${res.status}`;
    return false;
  } catch {
    serverState.isOnline = false;
    serverState.lastError = "Could not connect to backend server.";
    return false;
  } finally {
    serverState.isChecking = false;
  }
}

export async function fetchApi<T>(
  url: string,
  options?: FetchApiOptions
): Promise<T> {
  const { silent = false, ...fetchOptions } = options || {};

  const headers = new Headers(fetchOptions.headers);
  if (
    fetchOptions.body &&
    typeof fetchOptions.body === "string" &&
    !headers.has("Content-Type")
  ) {
    headers.set("Content-Type", "application/json");
  }

  try {
    const response = await fetch(url, {
      ...fetchOptions,
      headers,
    });

    if (!response.ok) {
      let errorMessage = `API Error: ${response.status} ${response.statusText}`;
      try {
        const text = await response.text();
        if (text) {
          try {
            const json = JSON.parse(text);
            if (json.error) errorMessage = json.error;
            else if (json.message) errorMessage = json.message;
            else errorMessage = text;
          } catch {
            errorMessage = text;
          }
        }
      } catch {
        // use fallback errorMessage
      }

      if (
        response.status === 502 ||
        response.status === 503 ||
        response.status === 504
      ) {
        serverState.isOnline = false;
        serverState.lastError = errorMessage;
      }

      if (!silent) {
        toast.error(errorMessage);
      }
      throw new Error(errorMessage);
    }

    serverState.isOnline = true;
    serverState.lastError = null;

    if (response.status === 204 || response.status === 202) {
      return {} as T;
    }

    return (await response.json()) as T;
  } catch (error) {
    if (error instanceof TypeError) {
      const msg = "Could not connect to backend server.";
      serverState.isOnline = false;
      serverState.lastError = msg;
      if (!silent) {
        toast.error(msg);
      }
      throw new Error(msg, { cause: error });
    }
    throw error;
  }
}

export interface ResourceOptions<T> {
  refreshIntervalMs?: number;
  initialData?: T;
  immediate?: boolean;
}

export interface Resource<T> {
  data: T | undefined;
  loading: boolean;
  error: Error | null;
  reload: (silent?: boolean) => Promise<void>;
  stopPolling: () => void;
}

export function createResource<T>(
  urlOrFn: string | (() => string | null),
  options: ResourceOptions<T> = {}
): Resource<T> {
  let data = $state<T | undefined>(options.initialData);
  let loading = $state<boolean>(options.immediate !== false);
  let error = $state<Error | null>(null);

  const getUrl = typeof urlOrFn === "function" ? urlOrFn : () => urlOrFn;
  let timer: ReturnType<typeof setInterval> | null = null;
  let visibilityListener: (() => void) | null = null;
  let requestSeq = 0;
  let lastUrl: string | null | undefined = undefined;

  async function reload(silent = false) {
    const url = getUrl();
    if (!url) {
      requestSeq += 1;
      data = undefined;
      error = null;
      loading = false;
      return;
    }

    const seq = ++requestSeq;
    if (!silent) {
      loading = true;
    }

    try {
      const result = await fetchApi<T>(url, { silent: true });
      if (seq !== requestSeq) return;
      data = result;
      error = null;
    } catch (err) {
      if (seq !== requestSeq) return;
      error = err instanceof Error ? err : new Error(String(err));
    } finally {
      if (seq === requestSeq) {
        loading = false;
      }
    }
  }

  function startPolling() {
    stopPolling();
    if (!options.refreshIntervalMs || options.refreshIntervalMs <= 0) return;

    timer = setInterval(() => {
      if (typeof document !== "undefined" && document.hidden) {
        return;
      }
      reload(true);
    }, options.refreshIntervalMs);
  }

  function stopPolling() {
    if (timer) {
      clearInterval(timer);
      timer = null;
    }
    if (visibilityListener && typeof document !== "undefined") {
      document.removeEventListener("visibilitychange", visibilityListener);
      visibilityListener = null;
    }
  }

  let hasEffect = false;
  if (typeof urlOrFn === "function" && options.immediate !== false) {
    try {
      $effect(() => {
        const nextUrl = getUrl();
        if (nextUrl === lastUrl) return;
        const urlChanged = lastUrl !== undefined && nextUrl !== lastUrl;
        lastUrl = nextUrl;
        if (urlChanged) {
          data = undefined;
          error = null;
        }
        reload(false);
      });
      hasEffect = true;
    } catch {
      // Called outside component lifecycle (e.g. in unit tests)
    }
  }

  if (!hasEffect && options.immediate !== false) {
    lastUrl = getUrl();
    reload(false);
  }

  if (options.refreshIntervalMs && options.refreshIntervalMs > 0) {
    startPolling();

    if (typeof document !== "undefined") {
      visibilityListener = () => {
        if (!document.hidden) {
          reload(true);
        }
      };
      document.addEventListener("visibilitychange", visibilityListener);
    }
  }

  try {
    onDestroy(() => {
      stopPolling();
    });
  } catch {
    // Called outside component lifecycle (e.g. in tests)
  }

  return {
    get data() {
      return data;
    },
    set data(val: T | undefined) {
      data = val;
    },
    get loading() {
      return loading;
    },
    get error() {
      return error;
    },
    reload,
    stopPolling,
  };
}

/**
 * Subscribes to real-time server-sent events for instant fleet health and sync updates.
 */
export function initEventStream(
  onEvent?: (event: { type: string }) => void
): () => void {
  if (typeof window === "undefined" || !("EventSource" in window))
    return () => {};

  const es = new EventSource("/api/events");
  es.onmessage = (e) => {
    try {
      const data = JSON.parse(e.data);
      onEvent?.(data);
    } catch {
      // ignore plain ping or malformed event
    }
  };

  return () => es.close();
}
