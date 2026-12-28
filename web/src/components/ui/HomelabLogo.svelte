<script lang="ts">
  import { cn, resolveIconUrl } from "@/lib/utils";

  interface Props {
    src?: string | null;
    name?: string;
    class?: string;
    size?: "sm" | "md" | "lg";
  }

  let {
    src = null,
    name = "Service",
    class: className = "",
    size = "md",
  }: Props = $props();

  let failed = $state(false);
  const resolved = $derived(resolveIconUrl(src, name));

  $effect(() => {
    // Reset failed state if target URL or name changes
    if (resolved) {
      failed = false;
    }
  });

  const sizeClasses = {
    sm: "size-6 text-[10px] rounded",
    md: "size-9 text-xs rounded-lg",
    lg: "size-11 text-sm rounded-xl",
  };

  const monogram = $derived.by(() => {
    const clean = (name || "App").replace(/[^a-zA-Z0-9\s]/g, "").trim();
    const parts = clean.split(/\s+/);
    if (parts.length > 1) {
      return (parts[0][0] + parts[1][0]).toUpperCase();
    }
    return clean.slice(0, 2).toUpperCase() || "AP";
  });
</script>

<div
  class={cn(
    "flex shrink-0 items-center justify-center overflow-hidden border border-border/70 bg-secondary/50 font-mono font-bold tracking-tight text-foreground transition-all select-none",
    sizeClasses[size],
    className
  )}
>
  {#if resolved && !failed}
    <img
      src={resolved}
      alt={name}
      class="size-full object-contain p-1.5 transition-transform duration-200 group-hover:scale-105"
      loading="lazy"
      onerror={() => (failed = true)}
    />
  {:else}
    <span class="text-muted-foreground">{monogram}</span>
  {/if}
</div>
