<script lang="ts">
  import type { Snippet } from "svelte";
  import { cn } from "@/lib/utils";

  interface Props {
    hoverable?: boolean;
    divClass?: string;
    class?: string;
    children?: Snippet;
  }

  let {
    hoverable = false,
    divClass = "relative overflow-x-auto",
    class: className = "",
    children,
  }: Props = $props();
</script>

<div class={divClass}>
  <table
    class={cn(
      "w-full border-collapse text-left font-sans text-xs text-foreground",
      hoverable &&
        "[&_tbody_tr]:transition-colors [&_tbody_tr]:hover:bg-secondary/40",
      className
    )}
  >
    {@render children?.()}
  </table>
</div>
