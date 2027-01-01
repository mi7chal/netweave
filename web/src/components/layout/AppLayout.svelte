<script lang="ts">
  import type { Snippet } from "svelte";
  import { SvelteURLSearchParams } from "svelte/reactivity";
  import { auth } from "@/lib/auth.svelte";
  import { router } from "@/lib/router.svelte";
  import { serverState, checkServerHealth, fetchApi } from "@/lib/api.svelte";
  import Link from "@/lib/Link.svelte";
  import SchemaModal from "@/components/ui/SchemaModal.svelte";
  import CommandPalette from "@/components/ui/CommandPalette.svelte";
  import { navGroups, getRouteTitle } from "@/lib/routes";
  import { toast } from "svelte-sonner";
  import {
    LogOut,
    KeyRound,
    Menu,
    X,
    LogIn,
    WifiOff,
    RefreshCw,
    Search,
    Shield,
    ShieldCheck,
  } from "@lucide/svelte";

  interface Props {
    children?: Snippet;
    showNavigation?: boolean;
  }

  let { children, showNavigation = true }: Props = $props();

  let mobileOpen = $state(false);
  let isPasswordModalOpen = $state(false);
  let isCommandOpen = $state(false);
  let oidcEnabled = $state(false);

  $effect(() => {
    if (!showNavigation || !auth.isAuthenticated) return;
    fetchApi<{ oidc_enabled?: boolean }>("/api/auth/check-oidc", {
      silent: true,
    })
      .then((data) => {
        oidcEnabled = Boolean(data?.oidc_enabled);
      })
      .catch(() => {});
  });

  $effect(() => {
    if (!showNavigation || typeof window === "undefined") return;
    const params = new SvelteURLSearchParams(window.location.search);
    const sso = params.get("sso");
    if (!sso) return;
    if (sso === "linked") {
      toast.success("SSO account linked successfully.");
      auth.init();
    } else if (sso === "already_linked") {
      toast.info("Your account is already linked to SSO.");
    } else if (sso === "in_use") {
      toast.error("That SSO account is already linked to another user.");
    } else if (sso === "link_failed") {
      toast.error("Failed to link SSO account. Please try again.");
    }
    params.delete("sso");
    const qs = params.toString();
    window.history.replaceState(
      {},
      document.title,
      qs ? `${window.location.pathname}?${qs}` : window.location.pathname
    );
  });

  function handleWindowKeydown(e: KeyboardEvent) {
    if (e.key === "Escape" && mobileOpen) {
      mobileOpen = false;
    }
  }

  const visibleGroups = $derived(
    navGroups
      .map((g) => ({
        ...g,
        items: g.items.filter((item) => !item.adminOnly || auth.isAdmin),
      }))
      .filter((g) => g.items.length > 0)
  );

  const pageTitle = $derived(getRouteTitle(router.currentPath));

  async function handleLogout() {
    await auth.logout();
    router.navigate("/login");
  }

  async function handlePasswordChange(
    vals: Record<string, string | undefined>
  ) {
    if (!vals.newPassword?.trim()) {
      const msg = "New password cannot be empty";
      toast.error(msg);
      throw new Error(msg);
    }
    if (vals.newPassword !== vals.confirmPassword) {
      const msg = "New passwords do not match";
      toast.error(msg);
      throw new Error(msg);
    }
    await auth.changePassword(
      vals.newPassword,
      vals.currentPassword || undefined
    );
    toast.success("Password changed successfully");
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

{#snippet offlineBanner()}
  {#if !serverState.isOnline}
    <div
      class="flex items-center justify-between border-b border-destructive/40 bg-destructive px-4 py-2 font-sans text-xs text-destructive-foreground shadow-sm"
    >
      <div class="flex items-center gap-2">
        <WifiOff class="size-4 shrink-0 animate-pulse" />
        <span class="font-medium">
          Backend server connection lost — NetWeave is currently offline.
        </span>
      </div>
      <button
        type="button"
        onclick={() => checkServerHealth()}
        disabled={serverState.isChecking}
        class="inline-flex items-center gap-1 rounded bg-black/25 px-2.5 py-1 text-[11px] font-semibold tracking-wider text-white uppercase transition hover:bg-black/40 disabled:opacity-50"
      >
        <RefreshCw
          class="size-3 {serverState.isChecking ? 'animate-spin' : ''}"
        />
        <span>{serverState.isChecking ? "Reconnecting..." : "Retry Now"}</span>
      </button>
    </div>
  {/if}
{/snippet}

{#snippet brandLogo()}
  <div class="flex items-center gap-2.5">
    <div
      class="flex size-7 items-center justify-center rounded-md border border-border bg-secondary shadow-xs"
    >
      <svg
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        class="size-4 text-primary"
      >
        <rect width="18" height="18" x="3" y="3" rx="2" />
        <path d="M7 8h10M7 12h10M7 16h4" />
        <circle cx="17" cy="16" r="1.5" class="fill-primary stroke-none" />
      </svg>
    </div>
    <div class="flex flex-col">
      <span
        class="font-sans text-xs font-bold tracking-tight text-foreground uppercase"
        >NetWeave</span
      >
      <span
        class="font-mono text-[9px] tracking-wider text-muted-foreground uppercase"
        >Rack IPAM</span
      >
    </div>
  </div>
{/snippet}

{#snippet navList(isMobile = false)}
  <div class="flex-1 space-y-4 overflow-y-auto py-3">
    {#each visibleGroups as group (group.label)}
      <div class="space-y-1">
        <div
          class="px-2.5 font-sans text-[10px] font-bold tracking-wider text-muted-foreground/75 uppercase"
        >
          {group.label}
        </div>
        {#each group.items as item (item.name)}
          {@const isActive =
            router.currentPath === item.href ||
            (item.href === "/devices" &&
              router.currentPath.startsWith("/devices/"))}
          <Link
            href={item.href}
            onclick={() => {
              if (isMobile) mobileOpen = false;
            }}
            class="flex items-center justify-between rounded-lg px-2.5 py-1.5 font-sans text-xs font-medium transition-colors {isActive
              ? 'border border-border/80 bg-secondary font-semibold text-foreground shadow-2xs'
              : 'text-muted-foreground hover:bg-secondary/50 hover:text-foreground'}"
          >
            <div class="flex items-center gap-2.5">
              <item.icon
                class="size-4 shrink-0 {isActive
                  ? 'text-primary'
                  : 'text-muted-foreground'}"
              />
              <span>{item.name}</span>
            </div>
            {#if isActive}
              <div class="size-1.5 rounded-full bg-primary shadow-xs"></div>
            {/if}
          </Link>
        {/each}
      </div>
    {/each}
  </div>

  <div class="space-y-1 border-t border-border pt-3">
    {#if auth.user}
      <div class="flex items-center justify-between px-2.5 py-1 text-xs">
        <span class="truncate font-sans font-medium text-foreground"
          >{auth.user.username}</span
        >
        <span
          class="rounded border border-border/60 bg-secondary px-1.5 py-0.5 font-mono text-[9px] text-muted-foreground uppercase"
          >{auth.user.role}</span
        >
      </div>
    {/if}
    <button
      type="button"
      onclick={() => {
        if (isMobile) mobileOpen = false;
        isPasswordModalOpen = true;
      }}
      class="flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 font-sans text-xs font-medium text-muted-foreground transition-colors hover:bg-secondary hover:text-foreground"
    >
      <KeyRound class="size-3.5" />
      <span>Password</span>
    </button>
    {#if oidcEnabled && auth.user}
      {#if auth.user.oidc_linked}
        <div
          class="flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 font-sans text-xs font-medium text-emerald-600 dark:text-emerald-400"
        >
          <ShieldCheck class="size-3.5" />
          <span>SSO linked</span>
        </div>
      {:else}
        <a
          href="/api/auth/link"
          onclick={() => {
            if (isMobile) mobileOpen = false;
          }}
          class="flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 font-sans text-xs font-medium text-muted-foreground transition-colors hover:bg-secondary hover:text-foreground"
        >
          <Shield class="size-3.5" />
          <span>Link SSO</span>
        </a>
      {/if}
    {/if}
    <button
      type="button"
      onclick={handleLogout}
      class="flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 font-sans text-xs font-medium text-rose-600 transition-colors hover:bg-rose-500/10 dark:text-rose-400"
    >
      <LogOut class="size-3.5" />
      <span>Sign Out</span>
    </button>
  </div>
{/snippet}

{#if !showNavigation}
  <div
    class="flex min-h-screen w-full flex-col bg-background font-sans text-foreground"
  >
    {@render offlineBanner()}
    <header
      class="flex h-14 shrink-0 items-center justify-between border-b border-border bg-card px-6"
    >
      {@render brandLogo()}
      {#if auth.isAuthenticated}
        <button
          type="button"
          onclick={handleLogout}
          class="flex items-center gap-1.5 rounded-md border border-border bg-secondary px-3 py-1.5 font-sans text-xs font-medium text-muted-foreground hover:text-foreground"
        >
          <LogOut class="size-3.5" /> <span>Sign Out</span>
        </button>
      {:else}
        <button
          type="button"
          onclick={() => router.navigate("/login")}
          class="flex items-center gap-1.5 rounded-md bg-primary px-3 py-1.5 font-sans text-xs font-semibold text-primary-foreground"
        >
          <LogIn class="size-3.5" /> <span>Sign In</span>
        </button>
      {/if}
    </header>
    <main class="mx-auto w-full max-w-7xl flex-1 p-6">
      {@render children?.()}
    </main>
  </div>
{:else}
  <div
    class="flex h-screen w-full flex-col overflow-hidden bg-background font-sans text-foreground"
  >
    {@render offlineBanner()}
    <div class="flex flex-1 overflow-hidden">
      <aside
        class="hidden w-60 shrink-0 flex-col border-r border-border bg-card/60 p-3 select-none lg:flex"
      >
        <div
          class="flex h-10 items-center justify-between border-b border-border px-2"
        >
          {@render brandLogo()}
          <span
            class="rounded border border-border/60 bg-secondary px-1.5 py-0.5 font-mono text-[9px] font-semibold text-muted-foreground"
            >v0.2</span
          >
        </div>
        {@render navList(false)}
      </aside>

      {#if mobileOpen}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="fixed inset-0 z-40 bg-black/70 lg:hidden"
          onclick={() => (mobileOpen = false)}
        ></div>
        <aside
          class="fixed inset-y-0 left-0 z-50 flex w-72 flex-col border-r border-border bg-card p-4 shadow-xl lg:hidden"
        >
          <div
            class="flex items-center justify-between border-b border-border pb-3"
          >
            {@render brandLogo()}
            <button
              type="button"
              onclick={() => (mobileOpen = false)}
              aria-label="Close navigation menu"
              class="rounded p-1 text-muted-foreground hover:text-foreground"
            >
              <X class="size-5" />
            </button>
          </div>
          {@render navList(true)}
        </aside>
      {/if}

      <div class="flex flex-1 flex-col overflow-hidden">
        <header
          class="flex h-12 shrink-0 items-center justify-between border-b border-border bg-card/60 px-4"
        >
          <div class="flex items-center gap-3">
            <button
              type="button"
              onclick={() => (mobileOpen = true)}
              aria-label="Open navigation menu"
              class="rounded p-1 text-muted-foreground lg:hidden"
            >
              <Menu class="size-5" />
            </button>
            <div class="flex items-center gap-1.5 font-sans text-xs">
              <span class="font-medium text-muted-foreground/70">NetWeave</span>
              <span class="text-border">/</span>
              <span
                class="font-semibold tracking-wide text-foreground uppercase"
                >{pageTitle}</span
              >
            </div>
          </div>
          <div class="flex items-center gap-3">
            <button
              type="button"
              onclick={() => (isCommandOpen = true)}
              aria-label="Open command palette"
              class="flex cursor-pointer items-center gap-2 rounded-md border border-border/80 bg-secondary/50 px-2 py-1 text-xs text-muted-foreground transition-all hover:border-border hover:bg-secondary hover:text-foreground sm:px-2.5"
            >
              <Search class="size-3.5" />
              <span class="hidden sm:inline">Search...</span>
              <kbd
                class="py-0.2 hidden rounded border border-border/60 bg-card px-1.5 font-mono text-[9px] text-muted-foreground sm:inline"
                >⌘K</kbd
              >
            </button>
            {#if auth.user}
              <span class="font-sans text-xs font-medium text-muted-foreground"
                >{auth.user.username}</span
              >
              <span
                class="rounded border border-border/60 bg-secondary px-2 py-0.5 font-mono text-[10px] font-semibold uppercase"
                >{auth.user.role}</span
              >
            {/if}
          </div>
        </header>

        <main
          class="mx-auto w-full max-w-7xl flex-1 overflow-y-auto p-4 md:p-6"
        >
          {@render children?.()}
        </main>
      </div>
    </div>
  </div>

  <SchemaModal
    open={isPasswordModalOpen}
    title="Change Password"
    description="Update your local dashboard password. If using SSO, leave current password blank."
    submitLabel="Update Password"
    fields={[
      {
        key: "currentPassword",
        label: "Current Password (Optional)",
        type: "password",
        placeholder: "Leave blank if SSO user",
      },
      {
        key: "newPassword",
        label: "New Password",
        type: "password",
        required: true,
        placeholder: "Enter new password",
      },
      {
        key: "confirmPassword",
        label: "Confirm New Password",
        type: "password",
        required: true,
        placeholder: "Repeat new password",
      },
    ]}
    onsubmit={handlePasswordChange}
    onclose={() => (isPasswordModalOpen = false)}
  />
  <CommandPalette bind:open={isCommandOpen} />
{/if}
