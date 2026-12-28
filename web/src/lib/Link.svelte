<script lang="ts">
  import { router } from "./router.svelte";
  import type { Snippet } from "svelte";
  import type { HTMLAnchorAttributes } from "svelte/elements";

  interface Props extends HTMLAnchorAttributes {
    href: string;
    class?: string;
    children?: Snippet;
  }

  let { href, class: className = "", children, ...restProps }: Props = $props();

  function handleClick(e: MouseEvent) {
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

    if (
      href.startsWith("/") &&
      !href.startsWith("//") &&
      !restProps.target &&
      restProps.target !== "_blank"
    ) {
      e.preventDefault();
      router.navigate(href);
    }
  }
</script>

<a {href} class={className} onclick={handleClick} {...restProps}>
  {@render children?.()}
</a>
