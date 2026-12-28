<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import { cn } from "@/lib/utils";

  interface Props extends HTMLButtonAttributes {
    variant?:
      "default" | "secondary" | "outline" | "destructive" | "ghost" | "link";
    size?: "xs" | "sm" | "md" | "lg" | "icon";
    children?: Snippet;
  }

  let {
    variant = "default",
    size = "sm",
    class: className = "",
    type = "button",
    disabled = false,
    children,
    onclick,
    ...rest
  }: Props = $props();

  const baseStyles =
    "inline-flex items-center justify-center font-sans font-medium transition-all select-none rounded-md outline-none focus-visible:ring-1 focus-visible:ring-primary active:scale-[0.98] disabled:pointer-events-none disabled:opacity-50 cursor-pointer";

  const variants = {
    default:
      "bg-primary text-primary-foreground shadow-xs hover:bg-primary/90 font-semibold",
    secondary:
      "bg-secondary text-secondary-foreground border border-border/80 hover:bg-secondary/80 shadow-2xs",
    outline:
      "border border-border bg-transparent text-foreground hover:bg-secondary hover:text-foreground",
    destructive:
      "bg-destructive text-destructive-foreground hover:bg-destructive/90 shadow-xs",
    ghost: "text-muted-foreground hover:bg-secondary hover:text-foreground",
    link: "text-primary underline-offset-4 hover:underline p-0 h-auto",
  };

  const sizes = {
    xs: "h-7 px-2.5 text-[11px] gap-1 rounded",
    sm: "h-8 px-3 text-xs gap-1.5",
    md: "h-9 px-4 text-xs gap-2",
    lg: "h-10 px-5 text-sm gap-2.5",
    icon: "size-8 p-0",
  };
</script>

<button
  {type}
  {disabled}
  {onclick}
  class={cn(baseStyles, variants[variant], sizes[size], className)}
  {...rest}
>
  {@render children?.()}
</button>
