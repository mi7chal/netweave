<script lang="ts">
  import { router } from "./router.svelte";
  import type { Snippet } from "svelte";
  import type { HTMLAnchorAttributes } from "svelte/elements";

  interface Props extends HTMLAnchorAttributes {
    href: string;
    class?: string;
    children?: Snippet;
  }

  let {
    href,
    class: className = "",
    onclick,
    children,
    ...restProps
  }: Props = $props();

  function handleClick(
    e: MouseEvent & { currentTarget: EventTarget & HTMLAnchorElement }
  ) {
    onclick?.(e);

    if (
      e.defaultPrevented ||
      e.button !== 0 ||
      e.metaKey ||
      e.ctrlKey ||
      e.shiftKey ||
      e.altKey
    ) {
      return;
    }

    const isInternal = href.startsWith("/") && !href.startsWith("//");
    const opensInSelf = !restProps.target || restProps.target === "_self";
    const isDownload =
      restProps.download != null && restProps.download !== false;

    if (isInternal && opensInSelf && !isDownload) {
      e.preventDefault();
      router.navigate(href);
    }
  }
</script>

<a {...restProps} {href} class={className} onclick={handleClick}>
  {@render children?.()}
</a>
