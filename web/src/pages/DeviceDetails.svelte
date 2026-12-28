<script lang="ts">
  import AppLayout from "@/components/layout/AppLayout.svelte";
  import ConfirmModal from "@/components/ui/ConfirmModal.svelte";
  import SchemaModal from "@/components/ui/SchemaModal.svelte";
  import DeviceInterfacesTab from "@/components/devices/DeviceInterfacesTab.svelte";
  import DeviceServicesTab from "@/components/devices/DeviceServicesTab.svelte";
  import Button from "@/components/ui/Button.svelte";
  import { createResource, fetchApi } from "@/lib/api.svelte";
  import { router, matchPath } from "@/lib/router.svelte";
  import Link from "@/lib/Link.svelte";
  import {
    DeviceType,
    type DeviceDetails,
    type DeviceListView,
  } from "@/lib/types";
  import { toast } from "svelte-sonner";
  import {
    ArrowLeft,
    Server,
    Pencil,
    Trash2,
    Cpu,
    Layers,
    HardDrive,
    Database,
    WifiOff,
    RefreshCw,
  } from "@lucide/svelte";

  const deviceId = $derived(
    matchPath("/devices/:id", router.currentPath).params.id || router.params.id
  );
  const deviceResource = createResource<DeviceDetails>(() =>
    deviceId ? `/api/devices/${deviceId}` : null
  );
  const devicesResource = createResource<DeviceListView[]>("/api/devices");
  const device = $derived(deviceResource.data);
  const parentDevice = $derived(
    device?.parent_device_id
      ? (devicesResource.data || []).find(
          (d) => d.id === device.parent_device_id
        )
      : undefined
  );

  let activeTab = $state<string>(
    typeof window !== "undefined" &&
      new URLSearchParams(window.location.search).get("tab") === "services"
      ? "services"
      : "interfaces"
  );

  function handleTabChange(newTab: string) {
    activeTab = newTab;
    if (typeof window !== "undefined") {
      const url = new URL(window.location.href);
      url.searchParams.set("tab", newTab);
      window.history.replaceState({}, "", url.toString());
    }
  }

  let isEditDeviceOpen = $state(false);
  let isDeleteDeviceOpen = $state(false);
  let isDeletingDevice = $state(false);

  const parentOptions = $derived([
    { value: "none", label: "None (Bare-metal)" },
    ...(devicesResource.data || [])
      .filter((d) => d.id !== device?.id)
      .map((d) => ({ value: d.id, label: d.hostname })),
  ]);

  async function handleEditDeviceSubmit(values: Record<string, unknown>) {
    if (!device) return;
    const payload = {
      hostname: String(values.hostname || "").trim(),
      device_type: (values.device_type as DeviceType) || DeviceType.Physical,
      parent_device_id:
        values.parent_device_id === "none" || !values.parent_device_id
          ? null
          : values.parent_device_id,
      os_info: values.os_info ? String(values.os_info).trim() : null,
      cpu_cores:
        values.cpu_cores && !isNaN(Number(values.cpu_cores))
          ? Number(values.cpu_cores)
          : null,
      ram_gb:
        values.ram_gb && !isNaN(Number(values.ram_gb))
          ? Number(values.ram_gb)
          : null,
      storage_gb:
        values.storage_gb && !isNaN(Number(values.storage_gb))
          ? Number(values.storage_gb)
          : null,
    };
    await fetchApi(`/api/devices/${device.id}`, {
      method: "PUT",
      body: JSON.stringify(payload),
    });
    toast.success("Device updated successfully");
    deviceResource.reload();
  }

  async function handleDeleteDevice() {
    if (!device) return;
    isDeletingDevice = true;
    try {
      await fetchApi(`/api/devices/${device.id}`, { method: "DELETE" });
      toast.success("Device deleted successfully");
      router.navigate("/devices");
    } finally {
      isDeletingDevice = false;
    }
  }
</script>

<AppLayout>
  <div class="flex flex-col gap-6">
    <button
      type="button"
      onclick={() => router.navigate("/devices")}
      class="flex w-fit items-center gap-1.5 text-xs font-medium text-muted-foreground hover:text-foreground"
    >
      <ArrowLeft class="size-3.5" />
      <span>Back to Devices</span>
    </button>

    {#if deviceResource.loading && !device}
      <div class="space-y-4">
        <div class="h-16 w-full animate-pulse rounded-xl bg-card"></div>
        <div class="grid grid-cols-1 gap-6 md:grid-cols-3">
          <div class="h-64 animate-pulse rounded-xl bg-card"></div>
          <div
            class="h-64 animate-pulse rounded-xl bg-card md:col-span-2"
          ></div>
        </div>
      </div>
    {:else if deviceResource.error}
      <div
        class="flex flex-col items-center justify-center rounded-xl border border-destructive/30 bg-card p-12 text-center shadow-xs"
      >
        <div
          class="mb-3 flex size-10 items-center justify-center rounded-xl border border-destructive/30 bg-destructive/10 text-destructive"
        >
          <WifiOff class="size-5" />
        </div>
        <h2 class="font-sans text-sm font-semibold text-foreground">
          Unable to Load Device
        </h2>
        <p class="mt-1 max-w-sm font-sans text-xs text-muted-foreground">
          {deviceResource.error.message ||
            "Failed to communicate with NetWeave backend."}
        </p>
        <div class="mt-4 flex items-center gap-2">
          <Button
            size="xs"
            variant="secondary"
            onclick={() => router.navigate("/devices")}
          >
            <span>Return to Devices</span>
          </Button>
          <Button size="xs" onclick={() => deviceResource.reload()}>
            <RefreshCw class="mr-1 size-3" />
            <span>Retry</span>
          </Button>
        </div>
      </div>
    {:else if !device}
      <div
        class="flex flex-col items-center justify-center rounded-xl border border-border bg-card p-12 text-center shadow-xs"
      >
        <Server class="size-8 text-muted-foreground" />
        <h2 class="mt-3 font-sans text-sm font-semibold text-foreground">
          Device Not Found
        </h2>
        <p class="mt-1 font-sans text-xs text-muted-foreground">
          The requested device may have been removed or does not exist.
        </p>
        <Button
          size="xs"
          class="mt-4"
          onclick={() => router.navigate("/devices")}
        >
          <span>Return to Devices</span>
        </Button>
      </div>
    {:else}
      <!-- Header banner -->
      <div
        class="flex flex-col justify-between gap-4 border-b border-border pb-5 sm:flex-row sm:items-center"
      >
        <div class="flex items-center gap-4">
          <div
            class="flex size-12 shrink-0 items-center justify-center rounded-xl border border-border bg-secondary text-foreground shadow-xs"
          >
            <Server class="size-6 text-primary" />
          </div>
          <div>
            <h1 class="text-xl font-bold tracking-tight text-foreground">
              {device.hostname}
            </h1>
            <div class="mt-1 flex items-center gap-2">
              <span
                class="rounded border border-border bg-secondary px-2 py-0.5 font-mono text-[10px] text-foreground"
              >
                {device.device_type}
              </span>
              <span class="text-muted-foreground/40">•</span>
              <span class="text-xs text-muted-foreground"
                >{device.os_info || "Unspecified OS"}</span
              >
            </div>
          </div>
        </div>

        <div class="flex items-center gap-2.5">
          <Button
            variant="secondary"
            size="xs"
            onclick={() => (isEditDeviceOpen = true)}
          >
            <Pencil class="mr-1 size-3" />
            <span>Edit Device</span>
          </Button>
          <Button
            variant="destructive"
            size="xs"
            onclick={() => (isDeleteDeviceOpen = true)}
          >
            <Trash2 class="mr-1 size-3" />
            <span>Delete</span>
          </Button>
        </div>
      </div>

      <!-- Main Layout: Hardware Card + Tabs -->
      <div class="grid grid-cols-1 gap-6 md:grid-cols-3">
        <!-- Hardware Specs Card -->
        <div
          class="flex h-fit flex-col gap-4 rounded-xl border border-border bg-card p-5 shadow-xs"
        >
          <h2
            class="text-xs font-bold tracking-wider text-muted-foreground uppercase"
          >
            Hardware Specifications
          </h2>
          <div class="space-y-3 divide-y divide-border text-xs">
            {#each [{ label: "CPU Cores", icon: Cpu, val: device.cpu_cores ? `${device.cpu_cores} Cores` : "—" }, { label: "Memory", icon: Layers, val: device.ram_gb ? `${device.ram_gb} GB` : "—" }, { label: "Storage", icon: HardDrive, val: device.storage_gb ? `${device.storage_gb} GB` : "—" }] as spec, i (spec.label)}
              <div
                class="flex items-center justify-between {i > 0
                  ? 'pt-3'
                  : 'pt-2'}"
              >
                <span class="flex items-center gap-2 text-muted-foreground">
                  <spec.icon class="size-3.5" />
                  <span>{spec.label}</span>
                </span>
                <span class="font-mono font-semibold text-foreground"
                  >{spec.val}</span
                >
              </div>
            {/each}
            <div class="flex items-center justify-between pt-3">
              <span class="flex items-center gap-2 text-muted-foreground">
                <Database class="size-3.5" />
                <span>Parent Hypervisor</span>
              </span>
              {#if parentDevice}
                <Link
                  href={`/devices/${parentDevice.id}`}
                  class="font-mono text-primary hover:underline"
                >
                  {parentDevice.hostname}
                </Link>
              {:else}
                <span class="font-mono text-muted-foreground"
                  >{device.parent_device_id || "None (Bare-metal)"}</span
                >
              {/if}
            </div>
          </div>
        </div>

        <!-- Details Tabs Content -->
        <div class="space-y-4 md:col-span-2">
          <div
            role="tablist"
            aria-label="Device sections"
            class="flex items-center gap-1.5 border-b border-border pb-2"
          >
            <button
              type="button"
              role="tab"
              aria-selected={activeTab === "interfaces"}
              onclick={() => handleTabChange("interfaces")}
              class="rounded-md px-3 py-1.5 font-sans text-xs font-semibold transition-all {activeTab ===
              'interfaces'
                ? 'bg-primary text-primary-foreground shadow-2xs'
                : 'text-muted-foreground hover:text-foreground'}"
            >
              Interfaces & IPs ({device.interfaces.length})
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={activeTab === "services"}
              onclick={() => handleTabChange("services")}
              class="rounded-md px-3 py-1.5 font-sans text-xs font-semibold transition-all {activeTab ===
              'services'
                ? 'bg-primary text-primary-foreground shadow-2xs'
                : 'text-muted-foreground hover:text-foreground'}"
            >
              Services ({device.services.length})
            </button>
          </div>

          {#if activeTab === "interfaces"}
            <DeviceInterfacesTab
              {device}
              onreload={() => deviceResource.reload()}
            />
          {:else}
            <DeviceServicesTab
              {device}
              onreload={() => deviceResource.reload()}
            />
          {/if}
        </div>
      </div>
    {/if}
  </div>

  <SchemaModal
    open={isEditDeviceOpen}
    title="Edit Device"
    description="Update hardware specs, operating system, and parent host."
    initialData={device
      ? { ...device, parent_device_id: device.parent_device_id || "none" }
      : null}
    fields={[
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
    ]}
    onsubmit={handleEditDeviceSubmit}
    onclose={() => (isEditDeviceOpen = false)}
  />

  <ConfirmModal
    open={isDeleteDeviceOpen}
    title="Delete Device?"
    description={`This will permanently delete ${device?.hostname} and all interfaces and mapped static IPs.`}
    confirmLabel="Delete Device"
    isSubmitting={isDeletingDevice}
    onclose={() => (isDeleteDeviceOpen = false)}
    onconfirm={handleDeleteDevice}
  />
</AppLayout>
