<script lang="ts">
  import Dialog from "@/components/ui/Dialog.svelte";
  import Button from "@/components/ui/Button.svelte";
  import type { Snippet } from "svelte";

  interface Props {
    open: boolean;
    title?: string;
    description?: string;
    submitLabel?: string;
    cancelLabel?: string;
    isSubmitting?: boolean;
    size?: "xs" | "sm" | "md" | "lg" | "xl";
    maxWidth?: string;
    onclose?: () => void;
    onsubmit?: (e: SubmitEvent) => void | Promise<void>;
    children?: Snippet;
  }

  let {
    open = $bindable(false),
    title = "",
    description = "",
    submitLabel = "Save",
    cancelLabel = "Cancel",
    isSubmitting = false,
    size = "md",
    onclose,
    onsubmit,
    children,
  }: Props = $props();
</script>

<Dialog {title} {description} bind:open {size} {onclose}>
  <form
    onsubmit={(e) => {
      e.preventDefault();
      onsubmit?.(e);
    }}
    class="space-y-4"
  >
    {@render children?.()}
    <div class="mt-4 flex justify-end gap-2 border-t border-border pt-3">
      <Button
        variant="secondary"
        size="xs"
        disabled={isSubmitting}
        onclick={onclose}
      >
        {cancelLabel}
      </Button>
      <Button type="submit" size="xs" disabled={isSubmitting}>
        {#if isSubmitting}
          Saving...
        {:else}
          {submitLabel}
        {/if}
      </Button>
    </div>
  </form>
</Dialog>
