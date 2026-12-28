<script lang="ts">
  import AppLayout from "@/components/layout/AppLayout.svelte";
  import CrudPage from "@/components/ui/CrudPage.svelte";
  import SchemaModal from "@/components/ui/SchemaModal.svelte";
  import HomelabLogo from "@/components/ui/HomelabLogo.svelte";
  import Card from "@/components/ui/Card.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import Button from "@/components/ui/Button.svelte";
  import { createResource, fetchApi, initEventStream } from "@/lib/api.svelte";
  import { createCrudState } from "@/lib/crud.svelte";
  import type { Integration } from "@/lib/types";
  import { cleanString } from "@/lib/utils";
  import { toast } from "svelte-sonner";
  import {
    Settings2,
    RefreshCw,
    Trash2,
    Clock,
    AlertCircle,
  } from "@lucide/svelte";

  const integrationsResource =
    createResource<Integration[]>("/api/integrations");

  $effect(() => {
    return initEventStream((event) => {
      if (event.type === "sync_completed") {
        integrationsResource.reload(true);
      }
    });
  });

  function formatLastSync(iso: string | null): string {
    if (!iso) return "Never synced";
    const d = new Date(iso);
    const ageMs = Date.now() - d.getTime();
    if (ageMs > 24 * 60 * 60 * 1000) {
      return `Synced ${d.toLocaleDateString()} ${d.toLocaleTimeString()}`;
    }
    return `Synced ${d.toLocaleTimeString()}`;
  }

  const crud = createCrudState<Integration>({
    resource: integrationsResource,
    itemNoun: "Integration",
    searchFilter: (i, q) =>
      i.name.toLowerCase().includes(q) ||
      i.provider_type.toLowerCase().includes(q),
    deleteEndpoint: (i) => `/api/integrations/${i.id}`,
  });

  let syncingIds = $state<Record<string, boolean>>({});

  $effect(() => {
    const hasActiveSync = crud.rawItems.some(
      (i) => i.status === "SYNCING" || i.status === "PENDING"
    );
    if (hasActiveSync) {
      const timer = setTimeout(() => integrationsResource.reload(true), 1500);
      return () => clearTimeout(timer);
    }
  });

  async function handleSync(id: string, name: string) {
    syncingIds = { ...syncingIds, [id]: true };
    try {
      await fetchApi(`/api/integrations/${id}/sync`, { method: "POST" });
      toast.success(`Sync initiated for ${name}`);
      integrationsResource.reload(true);
    } finally {
      setTimeout(() => {
        const next = { ...syncingIds };
        delete next[id];
        syncingIds = next;
      }, 1000);
    }
  }

  async function handleIntegrationSubmit(values: Record<string, unknown>) {
    const isPve = values.provider_type === "ProxmoxVE";
    const config = isPve
      ? {
          url: String(values.baseUrl || "").trim(),
          token_id: String(values.tokenId || "").trim(),
          token_secret: String(values.tokenSecret || "").trim(),
          allow_self_signed: Boolean(values.allowSelfSigned),
        }
      : {
          url: String(values.baseUrl || "").trim(),
          username: String(values.username || "").trim(),
          password: cleanString(values.password),
        };
    await fetchApi("/api/integrations", {
      method: "POST",
      body: JSON.stringify({
        name: String(values.name || "").trim(),
        provider_type: values.provider_type || "AdGuardHome",
        config,
      }),
    });
    toast.success("Integration added successfully");
    crud.reload();
  }
</script>

<AppLayout>
  <CrudPage
    title="Integrations"
    description="Manage third-party network providers and DNS synchronization."
    addLabel="Add Integration"
    emptyIcon={Settings2}
    emptyTitle="No integrations configured"
    emptyDescription="Connect your AdGuard Home or Proxmox VE controller."
    searchPlaceholder="Search integrations..."
    {crud}
  >
    <div class="grid grid-cols-1 gap-4 p-4 sm:grid-cols-2 lg:grid-cols-3">
      {#each crud.items as item (item.id)}
        {@const isSyncing = syncingIds[item.id] || item.status === "SYNCING"}
        {@const isError = Boolean(item.status?.startsWith("ERROR:"))}
        {@const errorDetail = isError
          ? item.status?.slice("ERROR:".length).trim()
          : null}
        <Card
          class="flex max-w-none flex-col justify-between border-border bg-card p-4"
        >
          <div>
            <div class="flex items-start justify-between gap-2">
              <div class="flex min-w-0 items-center gap-2.5">
                <HomelabLogo
                  name={item.provider_type}
                  src={item.provider_type === "AdGuardHome"
                    ? "adguard-home"
                    : item.provider_type === "ProxmoxVE"
                      ? "proxmox"
                      : null}
                  class="size-8"
                />
                <div class="min-w-0">
                  <h3
                    class="truncate font-sans text-xs font-semibold text-foreground"
                  >
                    {item.name}
                  </h3>
                  <p class="font-mono text-[10px] text-muted-foreground">
                    {item.provider_type}
                  </p>
                </div>
              </div>
              <Badge
                variant={item.status === "ACTIVE"
                  ? "success"
                  : item.status === "SYNCING"
                    ? "blue"
                    : isError
                      ? "destructive"
                      : "secondary"}
              >
                {isError ? "ERROR" : item.status || "IDLE"}
              </Badge>
            </div>

            {#if errorDetail}
              <div
                class="mt-2.5 flex items-start gap-1.5 rounded-md border border-destructive/30 bg-destructive/10 px-2.5 py-1.5 text-[11px] text-destructive"
              >
                <AlertCircle class="mt-0.5 size-3 shrink-0" />
                <span class="leading-snug break-words">{errorDetail}</span>
              </div>
            {/if}

            <div
              class="mt-3 flex items-center gap-1.5 font-mono text-[10px] text-muted-foreground"
            >
              <Clock class="size-3" />
              <span>{formatLastSync(item.last_sync_at)}</span>
            </div>
          </div>

          <div
            class="mt-4 flex items-center justify-between border-t border-border pt-3"
          >
            <Button
              size="xs"
              variant="secondary"
              onclick={() => handleSync(item.id, item.name)}
              disabled={isSyncing}
            >
              <RefreshCw
                class="mr-1 size-3 {isSyncing ? 'animate-spin' : ''}"
              />
              <span>{isSyncing ? "Syncing..." : "Sync Now"}</span>
            </Button>
            <Button
              size="xs"
              variant="destructive"
              class="!p-1.5"
              onclick={() => (crud.deleteItem = item)}
            >
              <Trash2 class="size-3.5" />
            </Button>
          </div>
        </Card>
      {/each}
    </div>

    {#snippet modals()}
      <SchemaModal
        open={crud.isCreateModalOpen}
        title="Add Integration"
        description="Connect external services to synchronize your network data and infrastructure."
        submitLabel="Connect Integration"
        fields={[
          {
            key: "name",
            label: "Integration Name",
            required: true,
            placeholder: "e.g. Primary AdGuard or PVE Cluster",
          },
          {
            key: "provider_type",
            label: "Provider Type",
            type: "select",
            options: [
              { value: "AdGuardHome", label: "AdGuard Home" },
              { value: "ProxmoxVE", label: "Proxmox VE" },
            ],
          },
          {
            key: "baseUrl",
            label: "Base URL",
            required: true,
            mono: true,
            placeholder: "http://192.168.1.5:3000",
          },
          {
            key: "username",
            label: "Username",
            colSpan: 1,
            placeholder: "admin",
            showWhen: (vals) => vals.provider_type !== "ProxmoxVE",
          },
          {
            key: "password",
            label: "Password",
            type: "password",
            colSpan: 1,
            placeholder: "••••••••",
            showWhen: (vals) => vals.provider_type !== "ProxmoxVE",
          },
          {
            key: "tokenId",
            label: "Token ID",
            mono: true,
            colSpan: 1,
            placeholder: "root@pam!netweave",
            showWhen: (vals) => vals.provider_type === "ProxmoxVE",
          },
          {
            key: "tokenSecret",
            label: "Token Secret",
            type: "password",
            mono: true,
            colSpan: 1,
            placeholder: "UUID token secret",
            showWhen: (vals) => vals.provider_type === "ProxmoxVE",
          },
          {
            key: "allowSelfSigned",
            label: "Allow Self-Signed TLS",
            type: "toggle",
            description:
              "Bypasses SSL/TLS validation for internal cluster nodes",
            showWhen: (vals) => vals.provider_type === "ProxmoxVE",
          },
        ]}
        onsubmit={handleIntegrationSubmit}
        onclose={() => (crud.isCreateModalOpen = false)}
      />
    {/snippet}
  </CrudPage>
</AppLayout>
