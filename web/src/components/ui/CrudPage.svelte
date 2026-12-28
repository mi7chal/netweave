<script lang="ts">
  import type { Component, Snippet } from "svelte";
  import PageHeader from "@/components/layout/PageHeader.svelte";
  import EmptyState from "@/components/ui/EmptyState.svelte";
  import ConfirmModal from "@/components/ui/ConfirmModal.svelte";
  import Button from "@/components/ui/Button.svelte";
  import Spinner from "@/components/ui/Spinner.svelte";
  import type { CrudViewState } from "@/lib/crud.svelte";
  import { Search, Plus, AlertCircle, RefreshCw, X } from "@lucide/svelte";

  interface Props {
    title: string;
    description?: string;
    crud?: CrudViewState;
    searchPlaceholder?: string;
    addLabel?: string;
    emptyTitle?: string;
    emptyDescription?: string;
    emptyIcon?: Component<{ class?: string }>;
    table?: Snippet;
    headerActions?: Snippet;
    children?: Snippet;
    modals?: Snippet;
  }

  let {
    title,
    description,
    crud,
    searchPlaceholder = "Search...",
    addLabel,
    emptyTitle = "No records found",
    emptyDescription = "Get started by adding your first record.",
    emptyIcon,
    table,
    headerActions,
    children,
    modals,
  }: Props = $props();

  const activeSearch = $derived(crud?.searchTerm ?? "");
  const activeLoading = $derived(crud?.loading ?? false);
  const activeError = $derived(crud?.error ?? null);
  const activeIsEmpty = $derived(crud?.isEmpty ?? false);
  const activeIsZeroMatch = $derived(crud?.isZeroMatch ?? false);
</script>

<div class="flex flex-col gap-6">
  <PageHeader {title} {description}>
    {#snippet search()}
      {#if crud}
        <div class="relative w-full sm:w-64">
          <Search
            class="pointer-events-none absolute top-1/2 left-3 size-3.5 -translate-y-1/2 text-muted-foreground"
          />
          <input
            type="text"
            value={activeSearch}
            oninput={(e) => {
              if (crud) crud.searchTerm = e.currentTarget.value;
            }}
            placeholder={searchPlaceholder}
            class="h-8.5 w-full rounded-md border border-border bg-card pr-8 pl-8 text-xs text-foreground transition-colors placeholder:text-muted-foreground/70 focus:border-primary focus:ring-1 focus:ring-primary focus:outline-none"
          />
          {#if activeSearch}
            <button
              type="button"
              onclick={() => {
                if (crud) crud.searchTerm = "";
              }}
              class="absolute top-1/2 right-2.5 -translate-y-1/2 cursor-pointer text-muted-foreground hover:text-foreground"
            >
              <X class="size-3" />
            </button>
          {/if}
        </div>
      {/if}
    {/snippet}

    {#snippet action()}
      {#if headerActions}{@render headerActions()}{/if}
      {#if addLabel}
        <Button size="xs" onclick={() => crud?.openCreate()}>
          <Plus class="mr-1 size-3.5" />
          <span>{addLabel}</span>
        </Button>
      {/if}
    {/snippet}
  </PageHeader>

  {#if activeError}
    <div
      class="flex items-center justify-between rounded-xl border border-destructive/30 bg-destructive/10 p-4 font-sans text-destructive shadow-2xs"
    >
      <div class="flex items-center gap-3">
        <div
          class="flex size-8 shrink-0 items-center justify-center rounded-lg border border-destructive/30 bg-card text-destructive"
        >
          <AlertCircle class="size-4" />
        </div>
        <div>
          <span class="block text-xs font-semibold text-foreground"
            >Failed to load {title.toLowerCase()}</span
          >
          <span class="text-[11px] text-destructive/90"
            >{activeError.message}</span
          >
        </div>
      </div>
      <Button size="xs" variant="secondary" onclick={() => crud?.reload()}>
        <RefreshCw class="mr-1 size-3" /> Retry
      </Button>
    </div>
  {:else if activeLoading && activeIsEmpty}
    <div
      class="flex items-center justify-center rounded-xl border border-border bg-card p-12"
    >
      <Spinner size="8" />
    </div>
  {:else if activeIsEmpty && !activeSearch}
    <EmptyState
      icon={emptyIcon}
      title={emptyTitle}
      description={emptyDescription}
      actionLabel={addLabel}
      onaction={() => crud?.openCreate()}
    />
  {:else if activeIsZeroMatch}
    <EmptyState
      title="No matching records"
      description={`No items match your search query '${activeSearch}'.`}
      actionLabel="Clear search"
      onaction={() => {
        if (crud) crud.searchTerm = "";
      }}
    />
  {:else}
    <div
      class="overflow-hidden rounded-xl border border-border bg-card shadow-xs"
    >
      {#if table}{@render table()}{/if}
      {@render children?.()}
    </div>
  {/if}

  {#if crud}
    <ConfirmModal
      open={!!crud.deleteItem}
      title={`Delete ${crud.itemNoun}?`}
      description={crud.deleteDescription}
      confirmLabel={`Delete ${crud.itemNoun}`}
      isSubmitting={crud.isDeleting}
      onclose={() => (crud.deleteItem = null)}
      onconfirm={crud.handleDeleteConfirm}
    />
  {/if}

  {@render modals?.()}
</div>
