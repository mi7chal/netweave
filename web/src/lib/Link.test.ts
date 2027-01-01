import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, fireEvent } from "@testing-library/svelte";
import Link from "./Link.svelte";
import { router } from "./router.svelte";

describe("Link.svelte", () => {
  beforeEach(() => {
    vi.restoreAllMocks();
    window.history.replaceState({}, "", "/dashboard");
  });

  it("calls consumer onclick and still navigates client-side", async () => {
    const navigateSpy = vi.spyOn(router, "navigate");
    const onclick = vi.fn();
    const { getByRole } = render(Link, {
      props: { href: "/devices", onclick },
    });

    const link = getByRole("link");
    const prevented = !(await fireEvent.click(link));

    expect(onclick).toHaveBeenCalledOnce();
    expect(prevented).toBe(true);
    expect(navigateSpy).toHaveBeenCalledWith("/devices");
  });

  it("respects preventDefault called by consumer onclick", async () => {
    const navigateSpy = vi.spyOn(router, "navigate");
    const onclick = vi.fn((e: MouseEvent) => e.preventDefault());
    const { getByRole } = render(Link, {
      props: { href: "/devices", onclick },
    });

    await fireEvent.click(getByRole("link"));

    expect(onclick).toHaveBeenCalledOnce();
    expect(navigateSpy).not.toHaveBeenCalled();
  });

  it("skips client-side navigation for target=_blank, download, external, and modified clicks", async () => {
    const navigateSpy = vi.spyOn(router, "navigate");

    for (const props of [
      { href: "/devices", target: "_blank" },
      { href: "/devices", download: "" },
      { href: "https://example.com" },
      { href: "//example.com/path" },
    ]) {
      const { getByRole, unmount } = render(Link, { props });
      const event = new MouseEvent("click", {
        bubbles: true,
        cancelable: true,
        button: 0,
      });
      getByRole("link").dispatchEvent(event);
      expect(event.defaultPrevented).toBe(false);
      unmount();
    }

    const { getByRole } = render(Link, { props: { href: "/devices" } });
    const link = getByRole("link");
    for (const init of [
      { button: 1 },
      { metaKey: true },
      { ctrlKey: true },
      { shiftKey: true },
      { altKey: true },
    ]) {
      const event = new MouseEvent("click", {
        bubbles: true,
        cancelable: true,
        ...init,
      });
      link.dispatchEvent(event);
      expect(event.defaultPrevented).toBe(false);
    }

    expect(navigateSpy).not.toHaveBeenCalled();
  });

  it("navigates client-side for target=_self", async () => {
    const navigateSpy = vi.spyOn(router, "navigate");
    const { getByRole } = render(Link, {
      props: { href: "/networks", target: "_self" },
    });

    const event = new MouseEvent("click", {
      bubbles: true,
      cancelable: true,
      button: 0,
    });
    getByRole("link").dispatchEvent(event);

    expect(event.defaultPrevented).toBe(true);
    expect(navigateSpy).toHaveBeenCalledWith("/networks");
  });
});
