<script lang="ts">
  import AppLayout from "@/components/layout/AppLayout.svelte";
  import CrudPage from "@/components/ui/CrudPage.svelte";
  import RowActions from "@/components/ui/RowActions.svelte";
  import SchemaModal, {
    type SchemaField,
  } from "@/components/ui/SchemaModal.svelte";
  import {
    Table,
    TableHead,
    TableHeadCell,
    TableBody,
    TableBodyRow,
    TableBodyCell,
  } from "@/components/ui/table";
  import Badge from "@/components/ui/Badge.svelte";
  import { createResource, fetchApi } from "@/lib/api.svelte";
  import { createCrudState } from "@/lib/crud.svelte";
  import Link from "@/lib/Link.svelte";
  import { compareIpv4, cleanString, cleanNumber } from "@/lib/utils";
  import { DeviceType, type DeviceListView } from "@/lib/types";
  import { toast } from "svelte-sonner";
  import { Server } from "@lucide/svelte";

  const devicesResource = createResource<DeviceListView[]>("/api/devices");

  const crud = createCrudState<DeviceListView>({
    resource: devicesResource,
    itemNoun: "Device",
    searchFilter: (d, q) =>
      d.hostname.toLowerCase().includes(q) ||
      d.device_type.toLowerCase().includes(q) ||
      Boolean(d.primary_ip && d.primary_ip.toLowerCase().includes(q)) ||
      Boolean(d.mac_address && d.mac_address.toLowerCase().includes(q)) ||
      Boolean(d.os_info && d.os_info.toLowerCase().includes(q)),
    sort: (list) =>
      [...list].sort((a, b) => {
        const group = (d: DeviceListView) =>
          d.is_static === true ? 0 : d.is_static === false ? 1 : 2;
        const diff = group(a) - group(b);
        return diff !== 0 ? diff : compareIpv4(a.primary_ip, b.primary_ip);
      }),
    deleteEndpoint: (d) => `/api/devices/${d.id}`,
  });

  const parentOptions = $derived([
    { value: "none", label: "None (Bare-metal)" },
    ...(devicesResource.data || [])
      .filter((d) => d.id !== crud.editItem?.id)
      .map((d) => ({ value: d.id, label: d.hostname })),
  ]);

  const deviceFields = $derived<SchemaField[]>([
    {
      key: "hostname",
      label: "Hostname",
      required: true,
      placeholder: "e.g. pve-node-01",
    },
    {
      key: "device_type",
      label: "Device Type",
      type: "select",
      colSpan: 1,
      options: Object.values(DeviceType).map((t) => ({ value: t, label: t })),
    },
    {
      key: "parent_device_id",
      label: "Parent Host",
      type: "select",
      colSpan: 1,
      options: parentOptions,
    },
    {
      key: "os_info",
      label: "Operating System",
      placeholder: "e.g. Debian 12 (Proxmox VE 8)",
    },
    {
      key: "cpu_cores",
      label: "CPU Cores",
      type: "number",
      min: 1,
      colSpan: 1,
      placeholder: "8",
    },
    {
      key: "ram_gb",
      label: "RAM (GB)",
      type: "number",
      min: 0.1,
      step: 0.5,
      colSpan: 1,
      placeholder: "32",
    },
    {
      key: "storage_gb",
      label: "Storage (GB)",
      type: "number",
      min: 1,
      colSpan: 1,
      placeholder: "1000",
    },
    {
      key: "mac_address",
      label: "MAC Address",
      mono: true,
      colSpan: 1,
      placeholder: "00:11:22:33:44:55",
      showWhen: (_, isEdit) => !isEdit,
    },
    {
      key: "ip_address",
      label: "Static IPv4",
      mono: true,
      colSpan: 1,
      placeholder: "192.168.1.10",
      showWhen: (_, isEdit) => !isEdit,
    },
  ]);

  async function handleDeviceSubmit(values: Record<string, unknown>) {
    const isEdit = Boolean(crud.editItem);
    const payload = {
      hostname: String(values.hostname || "").trim(),
      device_type: (values.device_type as DeviceType) || DeviceType.Physical,
      parent_device_id:
        values.parent_device_id === "none"
          ? null
          : cleanString(values.parent_device_id),
      os_info: cleanString(values.os_info),
      cpu_cores: cleanNumber(values.cpu_cores),
      ram_gb: cleanNumber(values.ram_gb),
      storage_gb: cleanNumber(values.storage_gb),
      ...(!isEdit && {
        mac_address: cleanString(values.mac_address),
        ip_address: cleanString(values.ip_address),
      }),
    };
    const url = isEdit ? `/api/devices/${crud.editItem!.id}` : "/api/devices";
    await fetchApi(url, {
      method: isEdit ? "PUT" : "POST",
      body: JSON.stringify(payload),
    });
    toast.success(
      isEdit ? "Device updated successfully" : "Device created successfully"
    );
    crud.reload();
  }
</script>

<AppLayout>
  <CrudPage
    title="Devices"
    description="Manage infrastructure hardware, virtual machines, and network interfaces."
    addLabel="Add Device"
    emptyIcon={Server}
    emptyTitle="No devices found"
    emptyDescription="Register your first hardware node, hypervisor, or virtual machine."
    searchPlaceholder="Search by hostname, IP, MAC, OS..."
    {crud}
  >
    {#snippet table()}
      <Table hoverable={true} divClass="relative overflow-x-auto">
        <TableHead class="text-xs">
          <TableHeadCell>Hostname</TableHeadCell>
          <TableHeadCell>Type</TableHeadCell>
          <TableHeadCell>Primary IP</TableHeadCell>
          <TableHeadCell>MAC Address</TableHeadCell>
          <TableHeadCell>Operating System</TableHeadCell>
          <TableHeadCell class="text-right">Actions</TableHeadCell>
        </TableHead>
        <TableBody class="divide-y divide-border text-xs">
          {#each crud.items as device (device.id)}
            <TableBodyRow>
              <TableBodyCell>
                <Link
                  href={`/devices/${device.id}`}
                  class="flex items-center gap-2 rounded font-semibold text-foreground hover:text-primary hover:underline focus-visible:ring-1 focus-visible:ring-primary focus-visible:outline-none"
                >
                  <Server class="size-3.5 shrink-0 text-muted-foreground" />
                  <span>{device.hostname}</span>
                </Link>
              </TableBodyCell>
              <TableBodyCell>
                <Badge variant="secondary">{device.device_type}</Badge>
              </TableBodyCell>
              <TableBodyCell>
                {#if device.primary_ip}
                  <div class="flex items-center gap-1.5 font-mono">
                    <span>{device.primary_ip}</span>
                    {#if device.is_static !== undefined && device.is_static !== null}
                      <Badge
                        variant={device.is_static ? "blue" : "secondary"}
                        class="text-[9px] uppercase"
                      >
                        {device.is_static ? "Static" : "DHCP"}
                      </Badge>
                    {/if}
                  </div>
                {:else}
                  <span class="font-mono text-muted-foreground">—</span>
                {/if}
              </TableBodyCell>
              <TableBodyCell>
                <span class="font-mono">{device.mac_address || "—"}</span>
              </TableBodyCell>
              <TableBodyCell>
                <span class="text-muted-foreground"
                  >{device.os_info || "—"}</span
                >
              </TableBodyCell>
              <TableBodyCell class="text-right">
                <RowActions
                  onedit={() => crud.openEdit(device)}
                  ondelete={() => (crud.deleteItem = device)}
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
        title={crud.editItem ? "Edit Device" : "Add Device"}
        description="Configure hardware specs, virtualization parent, and network mapping."
        initialData={crud.editItem
          ? {
              ...crud.editItem,
              parent_device_id: crud.editItem.parent_device_id || "none",
            }
          : null}
        fields={deviceFields}
        onsubmit={handleDeviceSubmit}
        onclose={() => crud.closeModals()}
      />
    {/snippet}
  </CrudPage>
</AppLayout>
