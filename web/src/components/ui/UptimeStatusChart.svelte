<script lang="ts">
  import type { ServiceCheckHistory } from "@/lib/types";

  interface Props {
    history?: ServiceCheckHistory[];
    totalBars?: number;
    compact?: boolean;
  }

  let { history = [], totalBars = 60, compact = false }: Props = $props();

  let hoveredIndex = $state<number | null>(null);

  const paddedHistory = $derived.by(() => {
    const padded = [...history];
    if (padded.length < totalBars) {
      const paddingCount = totalBars - padded.length;
      const now = Date.now();
      const baseTime =
        padded.length > 0
          ? new Date(padded[0].timestamp).getTime()
          : now - totalBars * 60000;

      const padding: ServiceCheckHistory[] = Array.from(
        { length: paddingCount },
        (_, idx) => ({
          timestamp: new Date(
            baseTime - (paddingCount - idx) * 60000
          ).toISOString(),
          status: "UNKNOWN",
        })
      );
      return [...padding, ...padded];
    }
    return padded.slice(-totalBars);
  });

  const uptimeRatio = $derived.by(() => {
    const activeChecks = paddedHistory.filter((c) => c.status !== "UNKNOWN");
    if (activeChecks.length === 0) return null;
    const upChecks = activeChecks.filter((c) => c.status === "UP");
    return (upChecks.length / activeChecks.length) * 100;
  });

  const summaryLabel = $derived(
    uptimeRatio === null
      ? "No health checks recorded yet"
      : `Service uptime history: ${uptimeRatio.toFixed(1)}% operational`
  );

  function formatDate(isoStr: string): string {
    try {
      const d = new Date(isoStr);
      return (
        d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) +
        " (" +
        d.toLocaleDateString([], { month: "short", day: "numeric" }) +
        ")"
      );
    } catch {
      return isoStr;
    }
  }
</script>

<div class="relative flex w-full flex-col gap-1.5 select-none">
  <!-- Chart Bars Section -->
  <div
    class="relative flex {compact
      ? 'h-5'
      : 'h-8'} w-full items-end justify-between {compact ? '' : 'pt-2'}"
  >
    <!-- Floating absolute tooltip -->
    {#if hoveredIndex !== null && paddedHistory[hoveredIndex]}
      {@const check = paddedHistory[hoveredIndex]}
      <div
        class="pointer-events-none absolute -top-12 left-1/2 z-30 flex -translate-x-1/2 flex-col items-center gap-0.5 rounded-lg border border-border bg-popover px-2.5 py-1 text-[11px] font-medium whitespace-nowrap text-popover-foreground shadow-xl"
      >
        <div class="flex items-center gap-1.5">
          <span
            class="size-1.5 rounded-full {check.status === 'UP'
              ? 'bg-emerald-500'
              : check.status === 'DOWN'
                ? 'bg-rose-500'
                : 'bg-muted-foreground/40'}"
          ></span>
          <span class="font-semibold tracking-wide">
            {check.status === "UP"
              ? "Operational"
              : check.status === "DOWN"
                ? "Outage detected"
                : "No status log"}
          </span>
        </div>
        <span class="text-[10px] text-muted-foreground">
          {formatDate(check.timestamp)}
        </span>
      </div>
    {/if}

    <!-- The Bars grid -->
    <div
      role="img"
      aria-label={summaryLabel}
      class="flex h-full w-full items-end justify-between gap-[2px]"
    >
      {#each paddedHistory as check, index (index)}
        {@const isUp = check.status === "UP"}
        {@const isDown = check.status === "DOWN"}
        {@const barColor = isUp
          ? "bg-emerald-500/80 hover:bg-emerald-400"
          : isDown
            ? "bg-rose-500 hover:bg-rose-400"
            : "bg-muted/60 hover:bg-muted"}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="h-full flex-1 rounded-xs transition-all duration-150 hover:-translate-y-0.5 hover:scale-y-110 {barColor}"
          onmouseenter={() => (hoveredIndex = index)}
          onmouseleave={() => (hoveredIndex = null)}
        ></div>
      {/each}
    </div>
  </div>

  <!-- Uptime Labels Section (only in full mode) -->
  {#if !compact}
    <div
      class="mt-0.5 flex items-center justify-between px-0.5 text-[10px] font-medium text-muted-foreground"
    >
      <span>History window</span>
      <span class="font-mono font-semibold tracking-wide text-foreground">
        Uptime: {uptimeRatio === null ? "—" : `${uptimeRatio.toFixed(1)}%`}
      </span>
      <span>Latest probe</span>
    </div>
  {/if}
</div>
