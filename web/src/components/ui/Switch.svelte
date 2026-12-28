<script lang="ts">
  import { Switch as SwitchPrimitive } from "bits-ui";
  import { cn } from "@/lib/utils";

  interface Props {
    checked?: boolean;
    disabled?: boolean;
    onchange?: (e: Event) => void;
    class?: string;
  }

  let {
    checked = $bindable(false),
    disabled = false,
    onchange,
    class: className = "",
  }: Props = $props();
</script>

<SwitchPrimitive.Root
  bind:checked
  {disabled}
  onCheckedChange={(val) => {
    checked = val;
    onchange?.(new Event("change"));
  }}
  class={cn(
    "peer inline-flex h-5 w-9 shrink-0 cursor-pointer items-center rounded-full border border-border/80 transition-colors focus-visible:ring-1 focus-visible:ring-primary focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50 data-[state=checked]:border-primary data-[state=checked]:bg-primary data-[state=unchecked]:bg-secondary",
    className
  )}
>
  <SwitchPrimitive.Thumb
    class="pointer-events-none block size-3.5 rounded-full bg-foreground shadow-xs transition-transform data-[state=checked]:translate-x-4 data-[state=checked]:bg-primary-foreground data-[state=unchecked]:translate-x-0.5"
  />
</SwitchPrimitive.Root>
