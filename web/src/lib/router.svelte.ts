export interface RouteMatch {
  matches: boolean;
  params: Record<string, string>;
}

export function matchPath(pattern: string, pathname: string): RouteMatch {
  const patternParts = pattern.split("/").filter(Boolean);
  const pathParts = pathname.split("/").filter(Boolean);

  if (patternParts.length !== pathParts.length) {
    return { matches: false, params: {} };
  }

  const params: Record<string, string> = {};

  for (let i = 0; i < patternParts.length; i++) {
    const patternPart = patternParts[i];
    const pathPart = pathParts[i];

    if (patternPart.startsWith(":")) {
      const paramName = patternPart.slice(1);
      params[paramName] = decodeURIComponent(pathPart);
    } else if (patternPart !== pathPart) {
      return { matches: false, params: {} };
    }
  }

  return { matches: true, params };
}

export function createRouter() {
  let currentPath = $state<string>(
    typeof window !== "undefined" ? window.location.pathname : "/"
  );
  let search = $state<string>(
    typeof window !== "undefined" ? window.location.search : ""
  );
  let params = $state<Record<string, string>>({});

  function update() {
    if (typeof window !== "undefined") {
      currentPath = window.location.pathname;
      search = window.location.search;
    }
  }

  if (typeof window !== "undefined") {
    window.addEventListener("popstate", update);
  }

  function navigate(to: string, options?: { replace?: boolean }) {
    if (typeof window === "undefined") return;

    if (options?.replace) {
      window.history.replaceState({}, "", to);
    } else {
      window.history.pushState({}, "", to);
    }
    update();
  }

  function setParams(newParams: Record<string, string>) {
    params = newParams;
  }

  return {
    get currentPath() {
      return currentPath;
    },
    get search() {
      return search;
    },
    get params() {
      return params;
    },
    navigate,
    setParams,
  };
}

export const router = createRouter();
