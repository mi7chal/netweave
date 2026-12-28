<script lang="ts">
  import { cn } from "@/lib/utils";

  interface Props {
    size?: "4" | "5" | "6" | "8" | "10" | string;
    class?: string;
  }

  let { size = "5", class: className = "" }: Props = $props();

  const sizeClasses: Record<string, string> = {
    "4": "size-4 border-[2px]",
    "5": "size-5 border-[2px]",
    "6": "size-6 border-[2px]",
    "8": "size-8 border-[3px]",
    "10": "size-10 border-[3px]",
  };
</script>

<div
  role="status"
  aria-label="Loading"
  class={cn(
    "shrink-0 animate-spin rounded-full border-border border-t-primary",
    sizeClasses[size] || "size-5 border-[2px]",
    className
  )}
>
  <span class="sr-only">Loading...</span>
</div>
