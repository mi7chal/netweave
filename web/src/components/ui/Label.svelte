<script lang="ts">
  import type { Snippet } from "svelte";
  import { cn } from "@/lib/utils";

  interface Props {
    for?: string;
    class?: string;
    children?: Snippet;
  }

  let { for: htmlFor, class: className = "", children }: Props = $props();
</script>

<label
  for={htmlFor}
  class={cn(
    "block text-xs leading-none font-medium text-foreground select-none peer-disabled:cursor-not-allowed peer-disabled:opacity-70",
    className
  )}
>
  {@render children?.()}
</label>
