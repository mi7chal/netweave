<script lang="ts">
  import Dialog from "@/components/ui/Dialog.svelte";
  import Button from "@/components/ui/Button.svelte";
  import { AlertTriangle } from "@lucide/svelte";

  interface Props {
    open: boolean;
    title?: string;
    description?: string;
    confirmLabel?: string;
    cancelLabel?: string;
    isSubmitting?: boolean;
    onclose?: () => void;
    onconfirm?: () => void | Promise<void>;
  }

  let {
    open = $bindable(false),
    title = "Are you sure?",
    description = "This action cannot be undone.",
    confirmLabel = "Delete",
    cancelLabel = "Cancel",
    isSubmitting = false,
    onclose,
    onconfirm,
  }: Props = $props();
</script>

<Dialog bind:open size="xs" {title} {description} srOnlyHeader={true} {onclose}>
  <div class="p-2 text-center">
    <div
      class="mx-auto mb-3 flex size-10 items-center justify-center rounded-full bg-destructive/10 text-destructive"
    >
      <AlertTriangle class="size-5" />
    </div>
    <h3 class="mb-1 text-sm font-semibold text-foreground">{title}</h3>
    <p class="mb-5 text-xs text-muted-foreground">{description}</p>
    <div class="flex justify-center gap-2">
      <Button
        variant="secondary"
        size="xs"
        disabled={isSubmitting}
        onclick={onclose}
      >
        {cancelLabel}
      </Button>
      <Button
        variant="destructive"
        size="xs"
        disabled={isSubmitting}
        onclick={onconfirm}
      >
        {#if isSubmitting}
          Deleting...
        {:else}
          {confirmLabel}
        {/if}
      </Button>
    </div>
  </div>
</Dialog>
