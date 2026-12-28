<script lang="ts">
  import type { Snippet } from "svelte";
  import { cn } from "@/lib/utils";

  interface Props {
    class?: string;
    children?: Snippet;
  }

  let { class: className = "", children }: Props = $props();
</script>

<th scope="col" class={cn("px-4 py-3 font-semibold", className)}>
  {@render children?.()}
</th>
