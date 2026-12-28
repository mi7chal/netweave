<script lang="ts">
  import type { Snippet } from "svelte";
  import { cn } from "@/lib/utils";

  interface Props {
    variant?:
      | "default"
      | "secondary"
      | "outline"
      | "success"
      | "warning"
      | "destructive"
      | "purple"
      | "blue";
    class?: string;
    children?: Snippet;
  }

  let {
    variant = "default",
    class: className = "",
    children,
  }: Props = $props();

  const variants = {
    default: "border-primary/30 bg-primary/10 text-primary",
    secondary: "border-border/80 bg-secondary/80 text-muted-foreground",
    outline: "border-border text-foreground bg-transparent",
    success:
      "border-emerald-500/30 bg-emerald-500/10 text-emerald-700 dark:text-emerald-400",
    warning:
      "border-amber-500/30 bg-amber-500/10 text-amber-700 dark:text-amber-400",
    destructive: "border-destructive/30 bg-destructive/10 text-destructive",
    purple:
      "border-purple-500/30 bg-purple-500/10 text-purple-700 dark:text-purple-400",
    blue: "border-sky-500/30 bg-sky-500/10 text-sky-700 dark:text-sky-400",
  };
</script>

<span
  class={cn(
    "inline-flex items-center gap-1 rounded border px-1.5 py-0.5 font-mono text-[10px] font-medium tracking-tight transition-colors select-none",
    variants[variant],
    className
  )}
>
  {@render children?.()}
</span>
