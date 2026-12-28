<script lang="ts">
  import type { Snippet } from "svelte";
  import { Dialog } from "bits-ui";
  import { cn } from "@/lib/utils";
  import { X } from "@lucide/svelte";

  interface Props {
    open: boolean;
    title?: string;
    description?: string;
    size?: "xs" | "sm" | "md" | "lg" | "xl";
    srOnlyHeader?: boolean;
    onclose?: () => void;
    children?: Snippet;
  }

  let {
    open = $bindable(false),
    title = "",
    description = "",
    size = "md",
    srOnlyHeader = false,
    onclose,
    children,
  }: Props = $props();

  const sizeClasses = {
    xs: "max-w-xs",
    sm: "max-w-sm",
    md: "max-w-md",
    lg: "max-w-lg",
    xl: "max-w-xl",
  };
</script>

<Dialog.Root
  bind:open
  onOpenChange={(isOpen) => {
    open = isOpen;
    if (!isOpen) onclose?.();
  }}
>
  <Dialog.Portal>
    <Dialog.Overlay
      class="fixed inset-0 z-50 bg-black/75 backdrop-blur-xs transition-opacity duration-150 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:animate-in data-[state=open]:fade-in-0"
    />
    <Dialog.Content
      class={cn(
        "fixed top-1/2 left-1/2 z-50 max-h-[90vh] w-[calc(100%-2rem)] -translate-x-1/2 -translate-y-1/2 overflow-y-auto rounded-xl border border-border bg-card p-5 shadow-2xl transition-all duration-150 outline-none data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-95 data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-95",
        sizeClasses[size]
      )}
    >
      <div
        class={cn(
          "flex items-start justify-between gap-3",
          srOnlyHeader ? "mb-0" : "mb-3"
        )}
      >
        <div class={srOnlyHeader ? "sr-only" : undefined}>
          {#if title}
            <Dialog.Title
              class="font-sans text-sm font-bold tracking-tight text-foreground"
            >
              {title}
            </Dialog.Title>
          {/if}
          {#if description}
            <Dialog.Description
              class="mt-1 font-sans text-xs text-muted-foreground"
            >
              {description}
            </Dialog.Description>
          {/if}
        </div>
        <Dialog.Close
          class={cn(
            "rounded-md p-1 text-muted-foreground/70 transition-colors hover:bg-secondary hover:text-foreground focus:outline-none",
            srOnlyHeader && "ml-auto"
          )}
        >
          <X class="size-4" />
          <span class="sr-only">Close</span>
        </Dialog.Close>
      </div>

      {@render children?.()}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
