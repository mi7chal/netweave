<script lang="ts">
  import { auth } from "@/lib/auth.svelte";
  import { router, matchPath } from "@/lib/router.svelte";
  import { fetchApi } from "@/lib/api.svelte";
  import { appSettings } from "@/lib/settings.svelte";
  import { Toaster } from "svelte-sonner";
  import { ModeWatcher, mode } from "mode-watcher";
  import { routes } from "@/lib/routes";
  import Dashboard from "@/pages/Dashboard.svelte";

  let isReady = $state(false);

  $effect(() => {
    Promise.all([
      auth.init(),
      fetchApi<Record<string, string>>("/api/settings/public", { silent: true })
        .then((data) => {
          appSettings.homepagePublic = data?.homepage_public === "true";
        })
        .catch(() => {}),
    ]).finally(() => {
      isReady = true;
    });
  });

  // Dynamic route resolution using routes registry
  const activeRoute = $derived.by(() => {
    const path = router.currentPath;

    if (path === "/" || path === "") return { redirect: "/dashboard" };
    if (path === "/status") return { redirect: "/dashboard" };
    if (path === "/topology") return { redirect: "/networks" };

    if (path === "/login") {
      const r = routes.find((entry) => entry.path === "/login");
      return { component: r?.component };
    }
    if (path === "/auth/callback") {
      const r = routes.find((entry) => entry.path === "/auth/callback");
      return { component: r?.component };
    }
    if (path.startsWith("/embed/")) {
      const r = routes.find((entry) => entry.path === path);
      if (r?.component) return { component: r.component };
    }

    if (path === "/dashboard") {
      if (!appSettings.homepagePublic && !auth.isAuthenticated) {
        return { redirect: "/login" };
      }
      return { isDashboard: true };
    }

    // Protected routes
    if (!auth.isAuthenticated) {
      return { redirect: "/login" };
    }
    if (!auth.isAdmin) {
      return { redirect: "/dashboard" };
    }

    for (const r of routes) {
      if (r.path.includes(":")) {
        const match = matchPath(r.path, path);
        if (match.matches) {
          return { component: r.component, params: match.params };
        }
      } else if (r.path === path) {
        return { component: r.component, params: {} };
      }
    }

    return { redirect: "/dashboard" };
  });

  // Keep router.params synced for any consumer reading it
  $effect(() => {
    router.setParams(activeRoute.params ?? {});
  });

  $effect(() => {
    if (isReady && activeRoute.redirect) {
      router.navigate(activeRoute.redirect, { replace: true });
    }
  });
</script>

<ModeWatcher defaultMode="dark" />
<Toaster
  position="top-right"
  theme={mode.current ?? "dark"}
  toastOptions={{
    classes: {
      toast: "bg-card border border-border text-foreground font-sans",
      title: "text-foreground font-medium",
      description: "text-muted-foreground text-xs",
    },
  }}
/>

{#if !isReady}
  <div
    class="flex min-h-screen w-full items-center justify-center bg-background text-foreground"
  >
    <div
      class="size-8 animate-spin rounded-full border-2 border-border border-t-primary"
    ></div>
  </div>
{:else if activeRoute.isDashboard}
  <Dashboard showNavigation={auth.isAuthenticated} />
{:else if activeRoute.component}
  {@const Component = activeRoute.component}
  <Component />
{/if}
