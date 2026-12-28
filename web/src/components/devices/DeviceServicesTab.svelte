<script lang="ts">
  import type { DeviceDetails } from "@/lib/types";
  import EmptyState from "@/components/ui/EmptyState.svelte";
  import HomelabLogo from "@/components/ui/HomelabLogo.svelte";
  import SchemaModal from "@/components/ui/SchemaModal.svelte";
  import Button from "@/components/ui/Button.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import { fetchApi } from "@/lib/api.svelte";
  import { toast } from "svelte-sonner";
  import { Server, Plus, ExternalLink } from "@lucide/svelte";

  interface Props {
    device: DeviceDetails;
    onreload: () => void;
  }

  let { device, onreload }: Props = $props();

  let isAddServiceOpen = $state(false);

  async function handleAddServiceSubmit(values: Record<string, unknown>) {
    const payload = {
      name: String(values.name || "").trim(),
      base_url: String(values.base_url || "").trim(),
      health_endpoint: values.health_endpoint
        ? String(values.health_endpoint).trim()
        : null,
      device_id: device.id,
      is_public: Boolean(values.is_public),
      icon_url: values.icon_url ? String(values.icon_url).trim() : null,
    };
    await fetchApi("/api/services", {
      method: "POST",
      body: JSON.stringify(payload),
    });
    toast.success("Service added successfully");
    onreload();
  }
</script>

<div class="space-y-4 pt-2">
  <div class="flex items-center justify-between">
    <h3 class="text-sm font-semibold text-foreground">Associated Services</h3>
    <Button size="xs" onclick={() => (isAddServiceOpen = true)}>
      <Plus class="mr-1 size-3.5" />
      <span>Add Service</span>
    </Button>
  </div>

  {#if device.services.length === 0}
    <EmptyState
      icon={Server}
      title="No Linked Services"
      description="There are no application services registered for this device yet."
      actionLabel="Add Service"
      onaction={() => (isAddServiceOpen = true)}
    />
  {:else}
    <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
      {#each device.services as srv (srv.id)}
        <a
          href={srv.base_url}
          target="_blank"
          rel="noopener noreferrer"
          class="flex flex-col justify-between rounded-xl border border-border bg-card p-3.5 shadow-xs transition-colors hover:border-primary/50"
        >
          <div class="flex items-start justify-between">
            <div class="flex items-center gap-2.5">
              <HomelabLogo name={srv.name} src={srv.icon_url} class="size-8" />
              <div>
                <h4 class="text-xs font-semibold text-foreground">
                  {srv.name}
                </h4>
                <p
                  class="max-w-[180px] truncate font-mono text-[10px] text-muted-foreground"
                >
                  {srv.base_url}
                </p>
              </div>
            </div>
            <ExternalLink class="size-3.5 text-muted-foreground" />
          </div>

          <div
            class="mt-3 flex items-center justify-between border-t border-border pt-2 text-xs"
          >
            <Badge
              variant={srv.status === "UP"
                ? "success"
                : srv.status === "DOWN"
                  ? "destructive"
                  : "warning"}
            >
              {srv.status || "UNKNOWN"}
            </Badge>
            <span class="font-mono text-[10px] text-muted-foreground">
              {srv.status === "UNKNOWN" && !srv.history?.length
                ? "—"
                : `${(srv.uptime_percentage ?? 100).toFixed(1)}%`}
            </span>
          </div>
        </a>
      {/each}
    </div>
  {/if}
</div>

<SchemaModal
  open={isAddServiceOpen}
  title="Add Service"
  description="Register a service hosted on this device."
  fields={[
    {
      key: "name",
      label: "Service Name",
      required: true,
      placeholder: "e.g. Plex Media Server",
    },
    {
      key: "base_url",
      label: "Base URL",
      required: true,
      mono: true,
      placeholder: "http://192.168.1.50:32400",
    },
    {
      key: "health_endpoint",
      label: "Health Endpoint (Optional)",
      mono: true,
      placeholder: "/identity or /health",
    },
    {
      key: "icon_url",
      label: "Icon Slug or URL",
      mono: true,
      placeholder: "e.g. plex, proxmox",
    },
    {
      key: "is_public",
      label: "Public Homepage",
      type: "toggle",
      description: "Display on public portal",
    },
  ]}
  onsubmit={handleAddServiceSubmit}
  onclose={() => (isAddServiceOpen = false)}
/>
