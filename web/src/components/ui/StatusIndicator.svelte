<script lang="ts">
  import { cn } from "@/lib/utils";

  interface Props {
    status: "healthy" | "degraded" | "syncing" | "offline" | "unknown";
    label?: string;
    sublabel?: string;
    class?: string;
  }

  let {
    status = "healthy",
    label,
    sublabel,
    class: className = "",
  }: Props = $props();

  const configs = {
    healthy: {
      pingColor: "bg-emerald-400",
      dotColor: "bg-emerald-500",
      textColor: "text-emerald-700 dark:text-emerald-400",
      border: "border-emerald-500/20 bg-emerald-500/5",
      defaultLabel: "All Systems Operational",
    },
    degraded: {
      pingColor: "bg-amber-400",
      dotColor: "bg-amber-500",
      textColor: "text-amber-700 dark:text-amber-400",
      border: "border-amber-500/20 bg-amber-500/5",
      defaultLabel: "Service Disruptions Detected",
    },
    syncing: {
      pingColor: "bg-sky-400",
      dotColor: "bg-sky-500",
      textColor: "text-sky-700 dark:text-sky-400",
      border: "border-sky-500/20 bg-sky-500/5",
      defaultLabel: "Synchronizing Telemetry",
    },
    offline: {
      pingColor: "bg-destructive",
      dotColor: "bg-destructive",
      textColor: "text-destructive",
      border: "border-destructive/30 bg-destructive/10",
      defaultLabel: "Connection Offline",
    },
    unknown: {
      pingColor: "bg-muted-foreground",
      dotColor: "bg-muted-foreground",
      textColor: "text-muted-foreground",
      border: "border-border/60 bg-secondary/50",
      defaultLabel: "Status Unknown",
    },
  };

  const current = $derived(configs[status] || configs.unknown);
</script>

<div
  class={cn(
    "inline-flex items-center gap-2.5 rounded-full border px-3 py-1 font-sans text-xs shadow-2xs transition-colors select-none",
    current.border,
    className
  )}
>
  <span class="relative flex size-2 shrink-0">
    <span
      class={cn(
        "absolute inline-flex size-full animate-ping rounded-full opacity-75",
        current.pingColor
      )}
    ></span>
    <span
      class={cn("relative inline-flex size-2 rounded-full", current.dotColor)}
    ></span>
  </span>

  <div class="flex items-center gap-1.5 font-medium">
    <span class={cn("text-xs font-semibold", current.textColor)}>
      {label || current.defaultLabel}
    </span>
    {#if sublabel}
      <span class="text-border">·</span>
      <span class="font-mono text-[11px] text-muted-foreground">{sublabel}</span
      >
    {/if}
  </div>
</div>
