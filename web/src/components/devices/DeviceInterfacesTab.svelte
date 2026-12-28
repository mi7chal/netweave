<script lang="ts">
  import type { DeviceDetails, InterfaceWithIps } from "@/lib/types";
  import { fetchApi } from "@/lib/api.svelte";
  import EmptyState from "@/components/ui/EmptyState.svelte";
  import ConfirmModal from "@/components/ui/ConfirmModal.svelte";
  import SchemaModal from "@/components/ui/SchemaModal.svelte";
  import Button from "@/components/ui/Button.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import { Network, Plus, Pencil, Trash2 } from "@lucide/svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    device: DeviceDetails;
    onreload: () => void;
  }

  let { device, onreload }: Props = $props();

  let interfaceTarget = $state<{ item?: InterfaceWithIps } | null>(null);
  let staticIpTarget = $state<{
    ipId?: string;
    currentIp?: string;
    interfaceId?: string;
    macAddress?: string | null;
    macLabel?: string;
  } | null>(null);
  let confirmState = $state<{
    title: string;
    desc: string;
    label: string;
    action: () => Promise<void>;
  } | null>(null);
  let isConfirming = $state(false);

  async function handleInterfaceSubmit(name: string, mac: string) {
    const edit = interfaceTarget?.item;
    const url = edit
      ? `/api/devices/${device.id}/interfaces/${edit.id}`
      : `/api/devices/${device.id}/interfaces`;
    await fetchApi(url, {
      method: edit ? "PUT" : "POST",
      body: JSON.stringify({
        name: name.trim(),
        mac_address: mac?.trim() || null,
      }),
    });
    toast.success(
      edit ? "Interface updated successfully" : "Interface added successfully"
    );
    interfaceTarget = null;
    onreload();
  }

  async function handleStaticIpSubmit(ip: string) {
    if (!staticIpTarget) return;
    const { ipId, interfaceId, macAddress } = staticIpTarget;
    const url = ipId
      ? `/api/devices/${device.id}/ips/${ipId}`
      : `/api/devices/${device.id}/ips`;
    await fetchApi(url, {
      method: ipId ? "PUT" : "POST",
      body: JSON.stringify(
        ipId
          ? { ip_address: ip.trim(), is_static: true }
          : {
              ip_address: ip.trim(),
              is_static: true,
              ...(interfaceId ? { interface_id: interfaceId } : {}),
              ...(macAddress ? { mac_address: macAddress } : {}),
            }
      ),
    });
    toast.success("Static IP reservation updated");
    staticIpTarget = null;
    onreload();
  }

  async function runConfirm() {
    if (!confirmState) return;
    isConfirming = true;
    try {
      await confirmState.action();
      confirmState = null;
      onreload();
    } finally {
      isConfirming = false;
    }
  }
</script>

<div class="space-y-4 pt-2">
  <div class="flex items-center justify-between">
    <h3 class="text-sm font-semibold text-foreground">Network Adapters</h3>
    <Button size="xs" onclick={() => (interfaceTarget = {})}>
      <Plus class="mr-1 size-3.5" />
      <span>Add Interface</span>
    </Button>
  </div>

  {#if device.interfaces.length === 0}
    <EmptyState
      icon={Network}
      title="No Network Interfaces"
      description="Add an interface (e.g. eth0) to assign IP addresses."
      actionLabel="Add Interface"
      onaction={() => (interfaceTarget = {})}
    />
  {:else}
    <div class="space-y-3">
      {#each device.interfaces as iface (iface.id)}
        <div class="rounded-xl border border-border bg-card p-3.5 shadow-xs">
          <div
            class="flex items-center justify-between border-b border-border pb-2.5"
          >
            <div class="flex items-center gap-2">
              <Network class="size-4 text-muted-foreground" />
              <span class="font-mono text-xs font-bold text-foreground"
                >{iface.name}</span
              >
              {#if iface.mac_address}
                <Badge variant="secondary" class="font-mono text-[10px]"
                  >{iface.mac_address}</Badge
                >
              {/if}
            </div>

            <div class="flex items-center gap-1">
              <Button
                size="xs"
                variant="secondary"
                onclick={() =>
                  (staticIpTarget = {
                    interfaceId: iface.id,
                    macAddress: iface.mac_address,
                    macLabel: iface.name,
                  })}
              >
                <Plus class="mr-1 size-3" /> IP
              </Button>
              <Button
                size="xs"
                variant="ghost"
                class="!p-1.5"
                onclick={() => (interfaceTarget = { item: iface })}
              >
                <Pencil class="size-3" />
              </Button>
              <Button
                size="xs"
                variant="destructive"
                class="!p-1.5"
                onclick={() =>
                  (confirmState = {
                    title: "Delete Interface?",
                    desc: `Delete network interface ${iface.name}?`,
                    label: "Delete",
                    action: async () => {
                      await fetchApi(
                        `/api/devices/${device.id}/interfaces/${iface.id}`,
                        { method: "DELETE" }
                      );
                      toast.success("Interface removed successfully");
                    },
                  })}
              >
                <Trash2 class="size-3" />
              </Button>
            </div>
          </div>

          <div class="mt-2.5">
            {#if iface.ips.length === 0}
              <p class="py-1 text-center text-xs text-muted-foreground">
                No IP addresses mapped.
              </p>
            {:else}
              <div class="space-y-1">
                {#each iface.ips as ip (ip.id)}
                  <div
                    class="flex items-center justify-between rounded bg-secondary/40 px-2.5 py-1 font-mono text-xs"
                  >
                    <div class="flex items-center gap-2">
                      <Badge
                        variant={ip.is_static ? "blue" : "secondary"}
                        class="text-[9px]"
                      >
                        {ip.is_static ? "STATIC" : "DHCP"}
                      </Badge>
                      <span>{ip.ip_address}</span>
                      <span class="text-[10px] text-muted-foreground"
                        >({ip.status})</span
                      >
                    </div>

                    <div class="flex items-center gap-2 font-sans">
                      <button
                        type="button"
                        onclick={() =>
                          (staticIpTarget = {
                            ipId: ip.id,
                            currentIp: ip.ip_address,
                            macLabel: iface.name,
                          })}
                        class="cursor-pointer text-[11px] text-muted-foreground hover:text-foreground"
                      >
                        Edit
                      </button>
                      <button
                        type="button"
                        onclick={() =>
                          (confirmState = {
                            title: "Release Static IP?",
                            desc: `Release static IP reservation ${ip.ip_address}?`,
                            label: "Release",
                            action: async () => {
                              await fetchApi(
                                `/api/devices/${device.id}/ips/${ip.id}`,
                                { method: "DELETE" }
                              );
                              toast.success("Static IP reservation released");
                            },
                          })}
                        class="cursor-pointer text-[11px] text-destructive hover:opacity-80"
                      >
                        Release
                      </button>
                    </div>
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  {/if}
</div>

<SchemaModal
  open={!!interfaceTarget}
  title={interfaceTarget?.item ? "Edit Interface" : "Add Interface"}
  description={interfaceTarget?.item
    ? "Update network interface settings."
    : "Attach a new network interface to this device."}
  submitLabel={interfaceTarget?.item ? "Save Changes" : "Add Interface"}
  initialData={interfaceTarget?.item}
  fields={[
    {
      key: "name",
      label: "Interface Name",
      required: true,
      placeholder: "e.g. eth0 or ens18",
    },
    {
      key: "mac_address",
      label: "MAC Address (Optional)",
      mono: true,
      placeholder: "00:11:22:33:44:55",
    },
  ]}
  onsubmit={(vals) =>
    handleInterfaceSubmit(String(vals.name), String(vals.mac_address || ""))}
  onclose={() => (interfaceTarget = null)}
/>

<SchemaModal
  open={!!staticIpTarget}
  title={staticIpTarget?.ipId ? "Edit Static IP" : "Assign Static IP"}
  description={`Assign a static IPv4 reservation to adapter '${staticIpTarget?.macLabel}'.`}
  submitLabel={staticIpTarget?.ipId ? "Update IP" : "Assign IP"}
  initialData={staticIpTarget?.currentIp
    ? { ip_address: staticIpTarget.currentIp }
    : null}
  fields={[
    {
      key: "ip_address",
      label: "Static IPv4 Address",
      required: true,
      mono: true,
      placeholder: "e.g. 192.168.1.50",
    },
  ]}
  onsubmit={(vals) => handleStaticIpSubmit(String(vals.ip_address))}
  onclose={() => (staticIpTarget = null)}
/>

<ConfirmModal
  open={!!confirmState}
  title={confirmState?.title}
  description={confirmState?.desc}
  confirmLabel={confirmState?.label}
  isSubmitting={isConfirming}
  onclose={() => (confirmState = null)}
  onconfirm={runConfirm}
/>
