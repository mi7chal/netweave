<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    description?: string;
    class?: string;
    search?: Snippet;
    action?: Snippet;
    children?: Snippet;
  }

  let {
    title,
    description,
    class: className = "",
    search,
    action,
    children,
  }: Props = $props();
</script>

<div
  class="flex flex-col gap-3 border-b border-border pb-4 sm:flex-row sm:items-center sm:justify-between {className}"
>
  <div>
    <h1 class="text-lg font-bold tracking-tight text-foreground">{title}</h1>
    {#if description}
      <p class="mt-0.5 text-xs text-muted-foreground">{description}</p>
    {/if}
  </div>

  <div class="flex flex-wrap items-center gap-2.5">
    {#if search}
      {@render search()}
    {/if}
    {#if action}
      {@render action()}
    {/if}
    {#if children}
      {@render children()}
    {/if}
  </div>
</div>
