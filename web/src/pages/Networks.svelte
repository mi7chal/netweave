<script lang="ts">
  import AppLayout from "@/components/layout/AppLayout.svelte";
  import CrudPage from "@/components/ui/CrudPage.svelte";
  import RowActions from "@/components/ui/RowActions.svelte";
  import SchemaModal from "@/components/ui/SchemaModal.svelte";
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
  import {
    cidrTotalHosts,
    compareIpv4,
    cleanString,
    cleanNumber,
  } from "@/lib/utils";
  import type { Network, NetworkIpView } from "@/lib/types";
  import { toast } from "svelte-sonner";
  import {
    Network as NetworkIcon,
    ChevronDown,
    ChevronRight,
    Server,
    RefreshCw,
  } from "@lucide/svelte";

  const networksResource = createResource<Network[]>("/api/networks");

  const crud = createCrudState<Network>({
    resource: networksResource,
    itemNoun: "Network",
    searchFilter: (n, q) =>
      n.name.toLowerCase().includes(q) ||
      n.cidr.toLowerCase().includes(q) ||
      Boolean(n.gateway && n.gateway.toLowerCase().includes(q)) ||
      Boolean(n.description && n.description.toLowerCase().includes(q)) ||
      Boolean(n.vlan_id && String(n.vlan_id).includes(q)),
    deleteEndpoint: (n) => `/api/networks/${n.id}`,
    deleteMessage: (n) =>
      `This will permanently delete the ${n.name} network (${n.cidr}) and all associated IP allocations.`,
  });

  let expandedNetworkId = $state<string | null>(null);
  let networkIps = $state<Record<string, NetworkIpView[]>>({});
  let loadingIps = $state<Record<string, boolean>>({});

  async function toggleExpand(networkId: string) {
    if (expandedNetworkId === networkId) {
      expandedNetworkId = null;
      return;
    }
    expandedNetworkId = networkId;
    if (!networkIps[networkId]) await loadNetworkIps(networkId);
  }

  async function loadNetworkIps(networkId: string) {
    loadingIps = { ...loadingIps, [networkId]: true };
    try {
      const data = await fetchApi<NetworkIpView[]>(
        `/api/networks/${networkId}/ips`
      );
      networkIps = {
        ...networkIps,
        [networkId]: [...(data || [])].sort((a, b) =>
          compareIpv4(a.ip_address, b.ip_address)
        ),
      };
    } finally {
      loadingIps = { ...loadingIps, [networkId]: false };
    }
  }

  async function handleNetworkSubmit(values: Record<string, unknown>) {
    const isEdit = Boolean(crud.editItem);
    const dns_servers = cleanString(values.dns_servers_text)
      ? String(values.dns_servers_text)
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean)
      : null;
    const payload = {
      name: String(values.name || "").trim(),
      cidr: String(values.cidr || "").trim(),
      vlan_id: cleanNumber(values.vlan_id),
      gateway: cleanString(values.gateway),
      dns_servers: dns_servers && dns_servers.length > 0 ? dns_servers : null,
      description: cleanString(values.description),
    };
    const url = isEdit ? `/api/networks/${crud.editItem!.id}` : "/api/networks";
    await fetchApi(url, {
      method: isEdit ? "PUT" : "POST",
      body: JSON.stringify(payload),
    });
    toast.success(
      isEdit ? "Network updated successfully" : "Network created successfully"
    );
    crud.reload();
  }
</script>

<AppLayout>
  <CrudPage
    title="Networks"
    description="Manage IP subnets, VLAN allocations, and inspect IP address distribution."
    addLabel="Add Network"
    emptyIcon={NetworkIcon}
    emptyTitle="No networks found"
    emptyDescription="Create your first subnet to begin allocating IP blocks."
    searchPlaceholder="Search by name, CIDR, VLAN, DNS..."
    {crud}
  >
    {#snippet table()}
      <Table hoverable={true} divClass="relative overflow-x-auto">
        <TableHead class="text-xs">
          <TableHeadCell class="w-8"></TableHeadCell>
          <TableHeadCell>Network</TableHeadCell>
          <TableHeadCell>CIDR Block</TableHeadCell>
          <TableHeadCell>Capacity</TableHeadCell>
          <TableHeadCell>Gateway</TableHeadCell>
          <TableHeadCell>DNS Servers</TableHeadCell>
          <TableHeadCell>Description</TableHeadCell>
          <TableHeadCell class="text-right">Actions</TableHeadCell>
        </TableHead>
        <TableBody class="divide-y divide-border text-xs">
          {#each crud.items as network (network.id)}
            {@const isExpanded = expandedNetworkId === network.id}
            {@const totalHosts = cidrTotalHosts(network.cidr)}
            {@const ips = networkIps[network.id] || []}
            {@const assignedCount =
              networkIps[network.id]?.length ?? network.assigned_ip_count ?? 0}
            {@const pct =
              totalHosts > 0
                ? Math.min(100, (assignedCount / totalHosts) * 100)
                : 0}

            <TableBodyRow class={isExpanded ? "bg-secondary/20" : ""}>
              <TableBodyCell class="p-2 text-center">
                <button
                  type="button"
                  onclick={() => toggleExpand(network.id)}
                  class="rounded p-1 text-muted-foreground hover:bg-secondary hover:text-foreground"
                  aria-label="Expand subnet"
                >
                  {#if isExpanded}<ChevronDown
                      class="size-3.5"
                    />{:else}<ChevronRight class="size-3.5" />{/if}
                </button>
              </TableBodyCell>
              <TableBodyCell>
                <div class="flex items-center gap-2">
                  <span class="font-semibold text-foreground"
                    >{network.name}</span
                  >
                  {#if network.vlan_id}<Badge
                      variant="purple"
                      class="font-mono text-[10px]"
                      >VLAN {network.vlan_id}</Badge
                    >{/if}
                </div>
              </TableBodyCell>
              <TableBodyCell
                ><span class="font-mono">{network.cidr}</span></TableBodyCell
              >
              <TableBodyCell class="min-w-[140px]">
                <div
                  class="mb-1 flex justify-between font-mono text-[10px] text-muted-foreground"
                >
                  <span>{assignedCount} assigned</span>
                  <span>{totalHosts} max</span>
                </div>
                <div
                  class="h-1.5 w-full overflow-hidden rounded-full bg-secondary"
                >
                  <div
                    class="h-full rounded-full transition-all duration-300 {pct >
                    85
                      ? 'bg-destructive'
                      : pct > 60
                        ? 'bg-amber-400'
                        : 'bg-primary'}"
                    style="width: {Math.min(
                      100,
                      Math.max(0, Math.round(pct))
                    )}%"
                  ></div>
                </div>
              </TableBodyCell>
              <TableBodyCell
                ><span class="font-mono">{network.gateway || "—"}</span
                ></TableBodyCell
              >
              <TableBodyCell>
                <span class="font-mono text-muted-foreground"
                  >{network.dns_servers?.join(", ") || "—"}</span
                >
              </TableBodyCell>
              <TableBodyCell class="max-w-xs truncate text-muted-foreground"
                >{network.description || "—"}</TableBodyCell
              >
              <TableBodyCell class="text-right">
                <RowActions
                  onedit={() => crud.openEdit(network)}
                  ondelete={() => (crud.deleteItem = network)}
                />
              </TableBodyCell>
            </TableBodyRow>

            {#if isExpanded}
              <TableBodyRow class="bg-secondary/10">
                <TableBodyCell colspan={8} class="p-3">
                  <div class="rounded-lg border border-border bg-card p-3">
                    <div class="mb-2 flex items-center justify-between">
                      <span class="text-xs font-semibold"
                        >Allocated IPs in {network.cidr} ({ips.length})</span
                      >
                      <button
                        type="button"
                        onclick={() => loadNetworkIps(network.id)}
                        class="flex items-center gap-1 font-mono text-[10px] text-muted-foreground hover:text-foreground"
                      >
                        <RefreshCw
                          class="size-3 {loadingIps[network.id]
                            ? 'animate-spin'
                            : ''}"
                        />
                        <span>Refresh</span>
                      </button>
                    </div>

                    {#if ips.length === 0}
                      <p class="py-2 text-xs text-muted-foreground">
                        No IP allocations recorded in this subnet yet.
                      </p>
                    {:else}
                      <Table
                        hoverable={true}
                        divClass="relative overflow-x-auto"
                      >
                        <TableHead class="text-[10px]">
                          <TableHeadCell>IP Address</TableHeadCell>
                          <TableHeadCell>Host Device</TableHeadCell>
                          <TableHeadCell>Interface</TableHeadCell>
                          <TableHeadCell>MAC Address</TableHeadCell>
                          <TableHeadCell>Status</TableHeadCell>
                          <TableHeadCell>Description</TableHeadCell>
                        </TableHead>
                        <TableBody
                          class="divide-y divide-border font-mono text-xs"
                        >
                          {#each ips as ip (ip.id)}
                            <TableBodyRow>
                              <TableBodyCell>{ip.ip_address}</TableBodyCell>
                              <TableBodyCell class="font-sans">
                                {#if ip.device_hostname && ip.device_id}
                                  <Link
                                    href={`/devices/${ip.device_id}`}
                                    class="inline-flex items-center gap-1 text-foreground hover:text-primary hover:underline"
                                  >
                                    <Server
                                      class="size-3 text-muted-foreground"
                                    />
                                    <span>{ip.device_hostname}</span>
                                  </Link>
                                {:else if ip.device_hostname}
                                  <div class="flex items-center gap-1">
                                    <Server
                                      class="size-3 text-muted-foreground"
                                    /><span>{ip.device_hostname}</span>
                                  </div>
                                {:else}—{/if}
                              </TableBodyCell>
                              <TableBodyCell
                                >{ip.interface_name || "—"}</TableBodyCell
                              >
                              <TableBodyCell
                                >{ip.mac_address || "—"}</TableBodyCell
                              >
                              <TableBodyCell>
                                <Badge
                                  variant={ip.status === "ACTIVE"
                                    ? "success"
                                    : ip.status === "RESERVED"
                                      ? "blue"
                                      : "secondary"}>{ip.status}</Badge
                                >
                              </TableBodyCell>
                              <TableBodyCell
                                class="font-sans text-muted-foreground"
                                >{ip.description || "—"}</TableBodyCell
                              >
                            </TableBodyRow>
                          {/each}
                        </TableBody>
                      </Table>
                    {/if}
                  </div>
                </TableBodyCell>
              </TableBodyRow>
            {/if}
          {/each}
        </TableBody>
      </Table>
    {/snippet}

    {#snippet modals()}
      <SchemaModal
        open={crud.isModalOpen}
        title={crud.editItem ? "Edit Network" : "Create Network"}
        description="Configure your subnet, VLAN, gateway, and DNS servers."
        initialData={crud.editItem
          ? {
              ...crud.editItem,
              dns_servers_text: (crud.editItem.dns_servers || []).join(", "),
            }
          : null}
        fields={[
          {
            key: "name",
            label: "Network Name",
            required: true,
            placeholder: "e.g. Home LAN",
          },
          {
            key: "cidr",
            label: "Subnet CIDR",
            required: true,
            mono: true,
            placeholder: "192.168.1.0/24",
          },
          {
            key: "vlan_id",
            label: "VLAN ID",
            type: "number",
            min: 1,
            max: 4094,
            colSpan: 1,
            placeholder: "10",
          },
          {
            key: "gateway",
            label: "Gateway",
            mono: true,
            colSpan: 1,
            placeholder: "192.168.1.1",
          },
          {
            key: "dns_servers_text",
            label: "DNS Servers (comma-separated)",
            mono: true,
            placeholder: "1.1.1.1, 1.0.0.1",
          },
          {
            key: "description",
            label: "Description",
            type: "textarea",
            placeholder: "Primary homelab trusted VLAN",
          },
        ]}
        onsubmit={handleNetworkSubmit}
        onclose={() => crud.closeModals()}
      />
    {/snippet}
  </CrudPage>
</AppLayout>
