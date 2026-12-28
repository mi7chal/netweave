<script lang="ts">
  import type { HTMLTextareaAttributes } from "svelte/elements";
  import { cn } from "@/lib/utils";

  interface Props extends HTMLTextareaAttributes {
    class?: string;
    value?: string;
  }

  let {
    class: className = "",
    value = $bindable(""),
    rows = 3,
    ...rest
  }: Props = $props();
</script>

<textarea
  bind:value
  {rows}
  class={cn(
    "flex w-full rounded-md border border-border bg-card px-3 py-2 font-sans text-xs text-foreground transition-colors placeholder:text-muted-foreground/70 focus:border-primary focus:ring-1 focus:ring-primary focus:outline-none disabled:cursor-not-allowed disabled:opacity-50",
    className
  )}
  {...rest}></textarea>
