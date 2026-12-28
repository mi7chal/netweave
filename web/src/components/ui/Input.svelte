<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";
  import { cn } from "@/lib/utils";

  interface Props extends HTMLInputAttributes {
    class?: string;
    value?: string | number | string[];
  }

  let {
    class: className = "",
    type = "text",
    value = $bindable(""),
    ...rest
  }: Props = $props();
</script>

<input
  {type}
  bind:value
  class={cn(
    "flex h-8.5 w-full rounded-md border border-border bg-card px-3 py-1.5 text-xs text-foreground transition-colors placeholder:text-muted-foreground/70 focus:border-primary focus:ring-1 focus:ring-primary focus:outline-none disabled:cursor-not-allowed disabled:opacity-50",
    className
  )}
  {...rest}
/>
