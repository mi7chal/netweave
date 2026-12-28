<script lang="ts">
  import AppLayout from "@/components/layout/AppLayout.svelte";
  import PageHeader from "@/components/layout/PageHeader.svelte";
  import EmptyState from "@/components/ui/EmptyState.svelte";
  import HomelabLogo from "@/components/ui/HomelabLogo.svelte";
  import UptimeStatusChart from "@/components/ui/UptimeStatusChart.svelte";
  import Card from "@/components/ui/Card.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import StatusIndicator from "@/components/ui/StatusIndicator.svelte";
  import {
    Table,
    TableHead,
    TableHeadCell,
    TableBody,
    TableBodyRow,
    TableBodyCell,
  } from "@/components/ui/table";
  import { createResource, initEventStream } from "@/lib/api.svelte";
  import type { DashboardResponse, Service } from "@/lib/types";
  import { auth } from "@/lib/auth.svelte";
  import { router } from "@/lib/router.svelte";
  import {
    Server,
    CheckCircle2,
    AlertOctagon,
    Activity,
    ArrowUpRight,
    LayoutGrid,
    ListFilter,
    ExternalLink,
    WifiOff,
    RefreshCw,
    Search,
  } from "@lucide/svelte";

  let { showNavigation }: { showNavigation?: boolean } = $props();

  const VIEW_MODE_KEY = "netweave.dashboard.viewMode";
  function readSavedViewMode(): "grid" | "dense" {
    try {
      const saved =
        typeof localStorage !== "undefined"
          ? localStorage.getItem(VIEW_MODE_KEY)
          : null;
      return saved === "dense" ? "dense" : "grid";
    } catch {
      return "grid";
    }
  }

  let viewMode = $state<"grid" | "dense">(readSavedViewMode());
  let searchQuery = $state("");

  function setViewMode(next: "grid" | "dense") {
    viewMode = next;
    try {
      if (typeof localStorage !== "undefined")
        localStorage.setItem(VIEW_MODE_KEY, next);
    } catch {
      // ignore storage errors
    }
  }

  const dashboard = createResource<DashboardResponse>("/api/dashboard", {
    refreshIntervalMs: 30000,
  });

  $effect(() => {
    return initEventStream((event) => {
      if (event.type === "services_updated") {
        dashboard.reload(true);
      }
    });
  });

  const services = $derived<Service[]>(dashboard.data?.services || []);
  const filteredServices = $derived.by(() => {
    const q = searchQuery.trim().toLowerCase();
    if (!q) return services;
    return services.filter(
      (s) =>
        s.name.toLowerCase().includes(q) ||
        s.base_url.toLowerCase().includes(q) ||
        Boolean(s.device_hostname?.toLowerCase().includes(q))
    );
  });
  const upCount = $derived(services.filter((s) => s.status === "UP").length);
  const downCount = $derived(
    services.filter((s) => s.status === "DOWN").length
  );
  const isHealthy = $derived(downCount === 0 && services.length > 0);

  const hasChecks = (s: Service) =>
    (s.history?.length ?? 0) > 0 || s.status === "UP" || s.status === "DOWN";
  const checkedServices = $derived(services.filter(hasChecks));
  const overallUptime = $derived.by(() => {
    if (checkedServices.length === 0) return null;
    const sum = checkedServices.reduce(
      (acc, s) => acc + (s.uptime_percentage ?? 100),
      0
    );
    return sum / checkedServices.length;
  });

  const formatUptime = (s: Service) =>
    hasChecks(s) ? `${(s.uptime_percentage ?? 100).toFixed(1)}%` : "—";
  const getBadgeVariant = (status?: string) =>
    status === "UP" ? "success" : status === "DOWN" ? "destructive" : "warning";
</script>

<AppLayout {showNavigation}>
  <div class="flex flex-col gap-6">
    <PageHeader
      title="Dashboard"
      description="Live homelab service index, application launcher, and fleet health monitoring."
    />

    {#if services.length > 0}
      <!-- Hardware Telemetry Ambient Status Strip -->
      <div
        class="flex flex-col gap-3 rounded-xl border border-border/80 bg-card p-4 shadow-xs sm:flex-row sm:items-center sm:justify-between"
      >
        <div class="flex items-center gap-3">
          <StatusIndicator
            status={isHealthy ? "healthy" : "degraded"}
            label={isHealthy
              ? "All Systems Operational"
              : "Service Disruptions Detected"}
            sublabel={isHealthy
              ? `All ${services.length} services responding`
              : `${downCount} of ${services.length} down`}
          />
        </div>
        <div
          class="flex items-center gap-2 font-mono text-xs text-muted-foreground"
        >
          <Activity class="size-3.5 text-primary" />
          <span
            >7-Day Fleet Availability: <strong class="text-foreground"
              >{overallUptime === null
                ? "—"
                : `${overallUptime.toFixed(1)}%`}</strong
            ></span
          >
        </div>
      </div>

      <!-- Precision Metric KPI Cards -->
      <div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
        {#each [{ title: "Total Services", val: services.length, sub: "registered", icon: Server, color: "text-primary" }, { title: "Operational", val: upCount, sub: `${services.length ? ((upCount / services.length) * 100).toFixed(0) : 100}% online`, icon: CheckCircle2, color: "text-emerald-700 dark:text-emerald-400" }, { title: "Outages", val: downCount, sub: downCount ? "attention required" : "zero outages", icon: AlertOctagon, color: downCount ? "text-destructive" : "text-muted-foreground" }, { title: "Availability", val: overallUptime === null ? "—" : `${overallUptime.toFixed(1)}%`, sub: "7-day avg uptime", icon: Activity, color: "text-primary" }] as m (m.title)}
          <Card class="p-3.5">
            <div
              class="flex items-center justify-between text-muted-foreground"
            >
              <span class="text-xs font-medium">{m.title}</span>
              <m.icon class="size-4 {m.color}" />
            </div>
            <div
              class="mt-1 font-mono text-xl font-bold tracking-tight text-foreground"
            >
              {m.val}
            </div>
            <span class="font-mono text-[10px] text-muted-foreground"
              >{m.sub}</span
            >
          </Card>
        {/each}
      </div>
    {/if}

    <div class="flex flex-col gap-4">
      <div
        class="flex flex-col gap-2.5 border-b border-border pb-2.5 sm:flex-row sm:items-center sm:justify-between"
      >
        <div class="flex items-center gap-2">
          <h2 class="text-sm font-semibold tracking-tight text-foreground">
            Bookmarks
          </h2>
          <Badge variant="secondary">{filteredServices.length}</Badge>
        </div>

        {#if services.length > 0}
          <div class="flex items-center gap-2">
            <div class="relative flex-1 sm:w-52">
              <Search
                class="pointer-events-none absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2 text-muted-foreground"
              />
              <input
                type="search"
                bind:value={searchQuery}
                placeholder="Filter services..."
                aria-label="Filter services"
                class="h-8 w-full rounded-md border border-border bg-card pr-2.5 pl-8 text-xs text-foreground placeholder:text-muted-foreground focus:border-primary focus:ring-1 focus:ring-primary focus:outline-none"
              />
            </div>
            <div
              class="flex items-center rounded-lg border border-border bg-card p-0.5 text-xs"
            >
              <button
                type="button"
                onclick={() => setViewMode("grid")}
                class="flex cursor-pointer items-center gap-1.5 rounded-md px-2.5 py-1 font-sans text-xs transition-colors {viewMode ===
                'grid'
                  ? 'border border-border/80 bg-secondary font-semibold text-foreground shadow-2xs'
                  : 'text-muted-foreground hover:text-foreground'}"
              >
                <LayoutGrid class="size-3.5" /> Cards
              </button>
              <button
                type="button"
                onclick={() => setViewMode("dense")}
                class="flex cursor-pointer items-center gap-1.5 rounded-md px-2.5 py-1 font-sans text-xs transition-colors {viewMode ===
                'dense'
                  ? 'border border-border/80 bg-secondary font-semibold text-foreground shadow-2xs'
                  : 'text-muted-foreground hover:text-foreground'}"
              >
                <ListFilter class="size-3.5" /> Table
              </button>
            </div>
          </div>
        {/if}
      </div>

      {#if dashboard.error}
        <div
          class="flex flex-col items-center justify-center rounded-xl border border-destructive/30 bg-card p-10 text-center shadow-xs"
        >
          <div
            class="mb-3 flex size-10 items-center justify-center rounded-xl border border-destructive/30 bg-destructive/10 text-destructive"
          >
            <WifiOff class="size-5" />
          </div>
          <h3 class="font-sans text-sm font-semibold text-foreground">
            Service Index Unavailable
          </h3>
          <p class="mt-1 max-w-md font-sans text-xs text-muted-foreground">
            {dashboard.error.message ||
              "Could not connect to NetWeave backend server."}
          </p>
          <button
            type="button"
            onclick={() => dashboard.reload()}
            class="mt-4 inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-border bg-secondary px-3 py-1.5 font-sans text-xs font-medium text-foreground transition-colors hover:bg-secondary/80"
          >
            <RefreshCw class="size-3.5" />
            <span>Retry Connection</span>
          </button>
        </div>
      {:else if dashboard.loading && services.length === 0}
        <div
          class="grid grid-cols-1 gap-4 sm:grid-cols-2 md:grid-cols-3 lg:grid-cols-4"
        >
          {#each Array(4) as _, i (i)}
            <div
              class="h-44 animate-pulse rounded-xl border border-border bg-card/60"
            ></div>
          {/each}
        </div>
      {:else if services.length === 0}
        <EmptyState
          icon={Server}
          title="Welcome to NetWeave"
          description={auth.isAdmin
            ? "Register your first homelab application to start monitoring uptime and health."
            : "No public services have been configured yet."}
          actionLabel={auth.isAdmin ? "Manage Services" : undefined}
          onaction={auth.isAdmin
            ? () => router.navigate("/services")
            : undefined}
        />
      {:else if filteredServices.length === 0}
        <EmptyState
          icon={Search}
          title="No matching services"
          description={`No services matched "${searchQuery}".`}
        />
      {:else if viewMode === "grid"}
        <div
          class="grid grid-cols-1 gap-4 sm:grid-cols-2 md:grid-cols-3 lg:grid-cols-4"
        >
          {#each filteredServices as service (service.id)}
            <a
              href={service.base_url}
              target="_blank"
              rel="noopener noreferrer"
              class="group flex flex-col justify-between rounded-xl border border-border bg-card p-3.5 transition-all hover:border-primary/50 hover:shadow-md"
            >
              <div>
                <div class="flex items-start justify-between">
                  <div class="flex min-w-0 items-center gap-2.5">
                    <HomelabLogo
                      src={service.icon_url}
                      name={service.name}
                      size="md"
                    />
                    <div class="min-w-0">
                      <h3
                        class="truncate text-xs font-semibold text-foreground transition-colors group-hover:text-primary"
                      >
                        {service.name}
                      </h3>
                      <span
                        class="block truncate font-mono text-[10px] text-muted-foreground"
                        >{service.health_endpoint || "/"}</span
                      >
                    </div>
                  </div>
                  <ArrowUpRight
                    class="size-3.5 text-muted-foreground transition-colors group-hover:text-foreground"
                  />
                </div>
                {#if service.device_hostname}
                  <Badge variant="secondary" class="mt-2 font-mono text-[10px]"
                    >{service.device_hostname}</Badge
                  >
                {/if}
                <p
                  class="mt-2 truncate font-mono text-[10px] text-muted-foreground"
                >
                  {service.base_url}
                </p>
                <div class="mt-2.5 border-t border-border/50 pt-2">
                  <UptimeStatusChart
                    history={service.history}
                    totalBars={20}
                    compact={true}
                  />
                </div>
              </div>
              <div
                class="mt-2.5 flex items-center justify-between border-t border-border pt-2 text-xs"
              >
                <Badge variant={getBadgeVariant(service.status)}
                  >{service.status || "UNKNOWN"}</Badge
                >
                <span class="font-mono text-[10px] text-muted-foreground"
                  >{formatUptime(service)}</span
                >
              </div>
            </a>
          {/each}
        </div>
      {:else}
        <div
          class="overflow-hidden rounded-xl border border-border bg-card shadow-xs"
        >
          <Table hoverable={true} divClass="relative overflow-x-auto">
            <TableHead class="text-xs">
              <TableHeadCell>Service</TableHeadCell>
              <TableHeadCell>Endpoint</TableHeadCell>
              <TableHeadCell class="min-w-[200px]"
                >Health Check Strip</TableHeadCell
              >
              <TableHeadCell>Uptime</TableHeadCell>
              <TableHeadCell>Status</TableHeadCell>
            </TableHead>
            <TableBody class="divide-y divide-border text-xs">
              {#each filteredServices as service (service.id)}
                <TableBodyRow>
                  <TableBodyCell>
                    <div class="flex items-center gap-2">
                      <HomelabLogo
                        name={service.name}
                        src={service.icon_url}
                        class="size-6"
                      />
                      <span class="font-semibold text-foreground"
                        >{service.name}</span
                      >
                      {#if service.device_hostname}
                        <span
                          class="font-mono text-[10px] text-muted-foreground"
                          >({service.device_hostname})</span
                        >
                      {/if}
                    </div>
                  </TableBodyCell>
                  <TableBodyCell>
                    <a
                      href={service.base_url}
                      target="_blank"
                      rel="noopener noreferrer"
                      class="flex items-center gap-1 font-mono text-muted-foreground hover:text-foreground"
                    >
                      <span class="max-w-xs truncate">{service.base_url}</span>
                      <ExternalLink class="size-3" />
                    </a>
                  </TableBodyCell>
                  <TableBodyCell
                    ><UptimeStatusChart
                      history={service.history}
                      totalBars={30}
                    /></TableBodyCell
                  >
                  <TableBodyCell
                    ><span class="font-mono">{formatUptime(service)}</span
                    ></TableBodyCell
                  >
                  <TableBodyCell
                    ><Badge variant={getBadgeVariant(service.status)}
                      >{service.status || "UNKNOWN"}</Badge
                    ></TableBodyCell
                  >
                </TableBodyRow>
              {/each}
            </TableBody>
          </Table>
        </div>
      {/if}
    </div>
  </div>
</AppLayout>
