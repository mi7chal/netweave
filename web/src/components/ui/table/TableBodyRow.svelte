<script lang="ts">
  import type { Snippet } from "svelte";
  import { cn } from "@/lib/utils";

  interface Props {
    class?: string;
    onclick?: () => void;
    children?: Snippet;
  }

  let { class: className = "", onclick, children }: Props = $props();
</script>

<tr
  {onclick}
  class={cn("transition-colors", onclick && "cursor-pointer", className)}
>
  {@render children?.()}
</tr>
