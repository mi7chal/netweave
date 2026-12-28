<script lang="ts">
  import type { Component, Snippet } from "svelte";
  import Button from "@/components/ui/Button.svelte";

  interface Props {
    icon?: Component<{ class?: string }>;
    title: string;
    description: string;
    actionLabel?: string;
    onaction?: () => void;
    children?: Snippet;
  }

  let {
    icon: Icon,
    title,
    description,
    actionLabel,
    onaction,
    children,
  }: Props = $props();
</script>

<div
  class="relative flex min-h-[220px] flex-col items-center justify-center overflow-hidden rounded-xl border border-dashed border-border/80 bg-secondary/15 p-8 text-center select-none"
>
  <!-- Subtle chassis texture lines -->
  <div
    class="pointer-events-none absolute inset-0 bg-[linear-gradient(to_right,var(--border)_1px,transparent_1px),linear-gradient(to_bottom,var(--border)_1px,transparent_1px)] bg-[size:24px_24px] opacity-10"
  ></div>

  {#if Icon}
    <div
      class="relative mb-3 flex size-10 items-center justify-center rounded-lg border border-border bg-card text-muted-foreground shadow-2xs"
    >
      <Icon class="size-4.5 text-primary/80" />
    </div>
  {/if}
  <h3 class="relative text-sm font-semibold tracking-tight text-foreground">
    {title}
  </h3>
  <p class="relative mt-1 max-w-sm text-xs text-muted-foreground">
    {description}
  </p>
  {#if actionLabel && onaction}
    <Button size="xs" class="relative mt-4" onclick={onaction}
      >{actionLabel}</Button
    >
  {/if}
  {@render children?.()}
</div>
