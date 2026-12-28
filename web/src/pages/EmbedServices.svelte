<script lang="ts">
  import HomelabLogo from "@/components/ui/HomelabLogo.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import { createResource } from "@/lib/api.svelte";
  import type { DashboardResponse, Service } from "@/lib/types";
  import { ExternalLink, Activity, WifiOff } from "@lucide/svelte";

  const dashboard = createResource<DashboardResponse>("/api/dashboard", {
    refreshIntervalMs: 30000,
  });
  const services = $derived<Service[]>(dashboard.data?.services || []);
  const upCount = $derived(services.filter((s) => s.status === "UP").length);
  const downCount = $derived(
    services.filter((s) => s.status === "DOWN").length
  );
  const isHealthy = $derived(downCount === 0 && services.length > 0);

  const hasChecks = (s: Service) =>
    (s.history?.length ?? 0) > 0 || s.status === "UP" || s.status === "DOWN";
  const formatUptime = (s: Service) =>
    hasChecks(s)
      ? `${(s.uptime_percentage ?? 100).toFixed(1)}% uptime`
      : "No checks yet";
  const getBadgeVariant = (status?: string) =>
    status === "UP" ? "success" : status === "DOWN" ? "destructive" : "warning";
</script>

<div
  class="min-h-screen bg-background p-4 text-foreground selection:bg-primary/20"
>
  <div class="mx-auto flex max-w-5xl flex-col gap-4">
    <!-- Header banner -->
    <div class="flex items-center justify-between border-b border-border pb-3">
      <div class="flex items-center gap-2">
        <div
          class="flex size-6 items-center justify-center rounded bg-primary/10 text-primary"
        >
          <Activity class="size-3.5" />
        </div>
        <span class="text-xs font-semibold tracking-tight"
          >Homelab Services</span
        >
        {#if services.length > 0}
          <Badge
            variant={isHealthy ? "success" : "destructive"}
            class="text-[10px]"
          >
            {isHealthy ? "HEALTHY" : `${downCount} OUTAGES`}
          </Badge>
        {:else if !dashboard.loading && !dashboard.error}
          <Badge variant="secondary" class="text-[10px]">IDLE</Badge>
        {/if}
      </div>
      <span class="font-mono text-[11px] text-muted-foreground">
        {upCount}/{services.length} operational
      </span>
    </div>

    <!-- Cards grid -->
    {#if dashboard.error}
      <div
        class="flex flex-col items-center justify-center gap-2 rounded-lg border border-destructive/30 bg-card p-6 text-center text-xs text-destructive"
      >
        <WifiOff class="size-4" />
        <span>Unable to load services: {dashboard.error.message}</span>
      </div>
    {:else if dashboard.loading && services.length === 0}
      <div class="grid grid-cols-1 gap-2.5 sm:grid-cols-2 md:grid-cols-3">
        {#each Array(6) as _, i (i)}
          <div
            class="h-20 animate-pulse rounded-lg border border-border bg-card/60"
          ></div>
        {/each}
      </div>
    {:else if services.length === 0}
      <div class="py-8 text-center text-xs text-muted-foreground">
        No public services configured.
      </div>
    {:else}
      <div class="grid grid-cols-1 gap-2.5 sm:grid-cols-2 md:grid-cols-3">
        {#each services as service (service.id)}
          <a
            href={service.base_url}
            target="_blank"
            rel="noopener noreferrer"
            class="group flex flex-col justify-between rounded-lg border border-border bg-card p-3 shadow-xs transition hover:border-primary/50 hover:shadow-sm"
          >
            <div class="flex items-start justify-between gap-2">
              <div class="flex items-center gap-2.5">
                <HomelabLogo
                  src={service.icon_url}
                  name={service.name}
                  size="sm"
                />
                <div class="flex flex-col">
                  <span
                    class="text-xs font-semibold text-foreground group-hover:text-primary"
                  >
                    {service.name}
                  </span>
                  <span
                    class="max-w-[140px] truncate text-[10px] text-muted-foreground"
                  >
                    {service.base_url.replace(/^https?:\/\//, "")}
                  </span>
                </div>
              </div>
              <ExternalLink
                class="size-3 text-muted-foreground opacity-0 transition group-hover:opacity-100"
              />
            </div>

            <div
              class="mt-2.5 flex items-center justify-between border-t border-border/50 pt-2 text-[10px]"
            >
              <span class="font-mono text-muted-foreground">
                {formatUptime(service)}
              </span>
              <Badge
                variant={getBadgeVariant(service.status)}
                class="px-1.5 py-0.5 text-[9px]"
              >
                {service.status || "UNKNOWN"}
              </Badge>
            </div>
          </a>
        {/each}
      </div>
    {/if}
  </div>
</div>
