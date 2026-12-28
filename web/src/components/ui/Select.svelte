<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLSelectAttributes } from "svelte/elements";
  import { cn } from "@/lib/utils";

  interface Props extends HTMLSelectAttributes {
    items?: { value: string | number; name?: string; label?: string }[];
    class?: string;
    value?: string | number | string[];
    children?: Snippet;
  }

  let {
    items,
    class: className = "",
    value = $bindable(""),
    children,
    ...rest
  }: Props = $props();
</script>

<div class="relative w-full">
  <select
    bind:value
    class={cn(
      "flex h-8.5 w-full appearance-none rounded-md border border-border bg-card px-3 py-1.5 pr-8 text-xs text-foreground transition-colors focus:border-primary focus:ring-1 focus:ring-primary focus:outline-none disabled:cursor-not-allowed disabled:opacity-50",
      className
    )}
    {...rest}
  >
    {#if items}
      {#each items as item (item.value)}
        <option value={item.value}
          >{item.name ?? item.label ?? item.value}</option
        >
      {/each}
    {/if}
    {@render children?.()}
  </select>
  <div
    class="pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2 text-muted-foreground"
  >
    <svg class="size-3.5 fill-current" viewBox="0 0 20 20">
      <path
        d="M5.293 7.293a1 1 0 011.414 0L10 10.586l3.293-3.293a1 1 0 111.414 1.414l-4 4a1 1 0 01-1.414 0l-4-4a1 1 0 010-1.414z"
      />
    </svg>
  </div>
</div>
