<script lang="ts">
  import AppLayout from "@/components/layout/AppLayout.svelte";
  import CrudPage from "@/components/ui/CrudPage.svelte";
  import RowActions from "@/components/ui/RowActions.svelte";
  import SchemaModal from "@/components/ui/SchemaModal.svelte";
  import HomelabLogo from "@/components/ui/HomelabLogo.svelte";
  import {
    Table,
    TableHead,
    TableHeadCell,
    TableBody,
    TableBodyRow,
    TableBodyCell,
  } from "@/components/ui/table";
  import Badge from "@/components/ui/Badge.svelte";
  import { createResource, fetchApi, initEventStream } from "@/lib/api.svelte";
  import { createCrudState } from "@/lib/crud.svelte";
  import { router } from "@/lib/router.svelte";
  import { cleanString } from "@/lib/utils";
  import type { Service, DeviceListView } from "@/lib/types";
  import { toast } from "svelte-sonner";
  import { Zap, ExternalLink } from "@lucide/svelte";

  const servicesResource = createResource<Service[]>("/api/services");
  const devicesResource = createResource<DeviceListView[]>("/api/devices");

  $effect(() => {
    return initEventStream((event) => {
      if (event.type === "services_updated") {
        servicesResource.reload(true);
      }
    });
  });

  const crud = createCrudState<Service>({
    resource: servicesResource,
    itemNoun: "Service",
    searchFilter: (s, q) =>
      s.name.toLowerCase().includes(q) ||
      s.base_url.toLowerCase().includes(q) ||
      Boolean(s.device_hostname && s.device_hostname.toLowerCase().includes(q)),
    deleteEndpoint: (s) => `/api/services/${s.id}`,
  });

  const deviceOptions = $derived([
    { value: "none", label: "None (Stand-alone service)" },
    ...(devicesResource.data || []).map((d) => ({
      value: d.id,
      label: `${d.hostname} (${d.primary_ip || "No IP"})`,
    })),
  ]);

  async function handleServiceSubmit(values: Record<string, unknown>) {
    const isEdit = Boolean(crud.editItem);
    const payload = {
      name: String(values.name || "").trim(),
      base_url: String(values.base_url || "").trim(),
      health_endpoint: cleanString(values.health_endpoint),
      device_id:
        values.device_id === "none" ? null : cleanString(values.device_id),
      is_public: Boolean(values.is_public),
      icon_url: cleanString(values.icon_url),
    };
    const url = isEdit ? `/api/services/${crud.editItem!.id}` : "/api/services";
    await fetchApi(url, {
      method: isEdit ? "PUT" : "POST",
      body: JSON.stringify(payload),
    });
    toast.success(
      isEdit ? "Service updated successfully" : "Service created successfully"
    );
    crud.reload();
  }
</script>

<AppLayout>
  <CrudPage
    title="Services"
    description="Manage your homelab applications, health endpoints, and monitoring."
    addLabel="Add Service"
    emptyIcon={Zap}
    emptyTitle="No services found"
    emptyDescription="Register your first homelab application to start tracking its status."
    searchPlaceholder="Search services by name, URL, device..."
    {crud}
  >
    {#snippet table()}
      <Table hoverable={true} divClass="relative overflow-x-auto">
        <TableHead class="text-xs">
          <TableHeadCell>Name</TableHeadCell>
          <TableHeadCell>URL</TableHeadCell>
          <TableHeadCell>Host Device</TableHeadCell>
          <TableHeadCell>Visibility</TableHeadCell>
          <TableHeadCell>Avg Uptime</TableHeadCell>
          <TableHeadCell>Status</TableHeadCell>
          <TableHeadCell class="text-right">Actions</TableHeadCell>
        </TableHead>
        <TableBody class="divide-y divide-border text-xs">
          {#each crud.items as service (service.id)}
            <TableBodyRow>
              <TableBodyCell>
                <div class="flex items-center gap-2.5">
                  <HomelabLogo
                    src={service.icon_url}
                    name={service.name}
                    size="sm"
                  />
                  <div>
                    <span class="font-semibold text-foreground"
                      >{service.name}</span
                    >
                    {#if service.health_endpoint}
                      <span
                        class="block font-mono text-[10px] text-muted-foreground"
                        >{service.health_endpoint}</span
                      >
                    {/if}
                  </div>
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
              <TableBodyCell>
                {#if service.device_id}
                  <button
                    type="button"
                    onclick={() =>
                      router.navigate(`/devices/${service.device_id}`)}
                  >
                    <Badge variant="secondary"
                      >{service.device_hostname || "View Device"}</Badge
                    >
                  </button>
                {:else}
                  <span class="font-mono text-muted-foreground">—</span>
                {/if}
              </TableBodyCell>
              <TableBodyCell>
                <Badge variant={service.is_public ? "success" : "secondary"}>
                  {service.is_public ? "Public" : "Private"}
                </Badge>
              </TableBodyCell>
              <TableBodyCell>
                <span class="font-mono text-xs">
                  {service.status === "UNKNOWN" && !service.history?.length
                    ? "—"
                    : `${(service.uptime_percentage ?? 100).toFixed(1)}%`}
                </span>
              </TableBodyCell>
              <TableBodyCell>
                <Badge
                  variant={service.status === "UP"
                    ? "success"
                    : service.status === "DOWN"
                      ? "destructive"
                      : "warning"}
                >
                  {service.status || "UNKNOWN"}
                </Badge>
              </TableBodyCell>
              <TableBodyCell class="text-right">
                <RowActions
                  onedit={() => crud.openEdit(service)}
                  ondelete={() => (crud.deleteItem = service)}
                />
              </TableBodyCell>
            </TableBodyRow>
          {/each}
        </TableBody>
      </Table>
    {/snippet}

    {#snippet modals()}
      <SchemaModal
        open={crud.isModalOpen}
        title={crud.editItem ? "Edit Service" : "New Service"}
        description="Configure service details, endpoint, and dashboard bookmark."
        initialData={crud.editItem
          ? { ...crud.editItem, device_id: crud.editItem.device_id || "none" }
          : null}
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
            key: "device_id",
            label: "Host Device",
            type: "select",
            options: deviceOptions,
          },
          {
            key: "icon_url",
            label: "Icon Slug or URL",
            mono: true,
            placeholder: "e.g. plex, proxmox, pi-hole",
          },
          {
            key: "is_public",
            label: "Public Homepage",
            type: "toggle",
            description: "Display on public portal",
          },
        ]}
        onsubmit={handleServiceSubmit}
        onclose={() => crud.closeModals()}
      />
    {/snippet}
  </CrudPage>
</AppLayout>
