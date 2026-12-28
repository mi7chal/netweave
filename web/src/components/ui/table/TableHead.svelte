<script lang="ts">
  import type { Snippet } from "svelte";
  import { cn } from "@/lib/utils";

  interface Props {
    class?: string;
    children?: Snippet;
  }

  let { class: className = "", children }: Props = $props();
</script>

<thead
  class={cn(
    "border-b border-border bg-secondary/35 text-[11px] font-semibold tracking-wider text-muted-foreground uppercase select-none",
    className
  )}
>
  <tr>
    {@render children?.()}
  </tr>
</thead>
