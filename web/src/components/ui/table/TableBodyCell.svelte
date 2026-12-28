<script lang="ts">
  import type { Snippet } from "svelte";
  import { cn } from "@/lib/utils";

  interface Props {
    class?: string;
    colspan?: number;
    children?: Snippet;
  }

  let { class: className = "", colspan, children }: Props = $props();
</script>

<td {colspan} class={cn("px-4 py-3 align-middle text-foreground", className)}>
  {@render children?.()}
</td>
