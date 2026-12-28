<script lang="ts">
  import { DropdownMenu } from "bits-ui";
  import { MoreHorizontal, Pencil, Trash2 } from "@lucide/svelte";

  interface Props {
    onedit?: () => void;
    ondelete?: () => void;
    editLabel?: string;
    deleteLabel?: string;
    disabled?: boolean;
    deleteDisabled?: boolean;
    deleteTooltip?: string;
  }

  let {
    onedit,
    ondelete,
    editLabel = "Edit",
    deleteLabel = "Delete",
    disabled = false,
    deleteDisabled = false,
    deleteTooltip,
  }: Props = $props();
</script>

<DropdownMenu.Root>
  <DropdownMenu.Trigger
    {disabled}
    aria-label="Open actions menu"
    class="flex size-7 cursor-pointer items-center justify-center rounded-md border border-border/50 text-muted-foreground transition-all hover:border-border hover:bg-secondary hover:text-foreground focus:outline-none disabled:pointer-events-none disabled:opacity-50"
  >
    <MoreHorizontal class="size-3.5" />
  </DropdownMenu.Trigger>

  <DropdownMenu.Portal>
    <DropdownMenu.Content
      align="end"
      sideOffset={4}
      class="z-50 min-w-32 rounded-lg border border-border bg-popover p-1 text-xs shadow-xl outline-none data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-95 data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-95"
    >
      {#if onedit}
        <DropdownMenu.Item
          class="flex cursor-pointer items-center gap-2 rounded px-2.5 py-1.5 font-medium text-foreground transition-colors outline-none select-none hover:bg-secondary focus:bg-secondary"
          onSelect={onedit}
        >
          <Pencil class="size-3 text-muted-foreground" />
          <span>{editLabel}</span>
        </DropdownMenu.Item>
      {/if}

      {#if ondelete}
        <DropdownMenu.Item
          disabled={deleteDisabled}
          class="flex cursor-pointer items-center gap-2 rounded px-2.5 py-1.5 font-medium text-rose-600 transition-colors outline-none select-none hover:bg-rose-500/10 focus:bg-rose-500/10 disabled:pointer-events-none disabled:opacity-40 dark:text-rose-400"
          onSelect={ondelete}
        >
          <Trash2 class="size-3" />
          <span title={deleteTooltip}>{deleteLabel}</span>
        </DropdownMenu.Item>
      {/if}
    </DropdownMenu.Content>
  </DropdownMenu.Portal>
</DropdownMenu.Root>
