<script lang="ts">
  import { auth } from "@/lib/auth.svelte";
  import { router } from "@/lib/router.svelte";
  import { fetchApi, serverState, checkServerHealth } from "@/lib/api.svelte";
  import Label from "@/components/ui/Label.svelte";
  import Input from "@/components/ui/Input.svelte";
  import Button from "@/components/ui/Button.svelte";
  import {
    LogIn,
    Shield,
    Eye,
    EyeOff,
    WifiOff,
    AlertCircle,
    RefreshCw,
  } from "@lucide/svelte";

  let username = $state("");
  let password = $state("");
  let showPassword = $state(false);
  let error = $state("");
  let isSubmitting = $state(false);
  let oidcEnabled = $state(false);
  let isCheckingHealth = $state(false);

  $effect(() => {
    if (auth.isAuthenticated) {
      router.navigate("/dashboard");
    }
  });

  async function probeServer() {
    isCheckingHealth = true;
    try {
      const data = await fetchApi<{ oidc_enabled: boolean }>(
        "/api/auth/check-oidc",
        { silent: true }
      );
      oidcEnabled = data.oidc_enabled;
      if (error && error.includes("connect to backend")) {
        error = "";
      }
    } catch {
      // serverState will update reactively if unreachable
    } finally {
      isCheckingHealth = false;
    }
  }

  $effect(() => {
    probeServer();

    if (typeof window !== "undefined") {
      const params = new URLSearchParams(window.location.search);
      if (params.get("error") === "auth_failed") {
        error =
          "Authentication failed. The account might be inactive or auto-import might be disabled.";
        window.history.replaceState(
          {},
          document.title,
          window.location.pathname
        );
      }
    }
  });

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    error = "";
    isSubmitting = true;
    try {
      await auth.login(username.trim(), password, { silent: true });
      router.navigate("/dashboard");
    } catch (err) {
      const msg =
        err instanceof Error
          ? err.message
          : "Invalid credentials. Please try again.";
      error = msg;
    } finally {
      isSubmitting = false;
    }
  }

  function handleOidcLogin() {
    window.location.href = "/api/auth/login";
  }

  async function handleRetryConnection() {
    const online = await checkServerHealth();
    if (online) {
      await probeServer();
    }
  }
</script>

<div
  class="flex min-h-screen w-full items-center justify-center bg-background p-4 text-foreground selection:bg-primary/20 selection:text-primary"
>
  <div
    class="w-full max-w-sm rounded-xl border border-border bg-card p-6 shadow-xl transition-all"
  >
    <!-- Header with NetWeave Brand Mark -->
    <div class="flex flex-col items-center text-center">
      <div
        class="flex size-11 items-center justify-center rounded-xl border border-border bg-secondary shadow-xs"
      >
        <svg
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          class="size-6 text-primary"
        >
          <rect width="18" height="18" x="3" y="3" rx="2" />
          <path d="M7 8h10M7 12h10M7 16h4" />
          <circle cx="17" cy="16" r="1.5" class="fill-primary stroke-none" />
        </svg>
      </div>
      <div class="mt-3 flex items-center gap-1.5">
        <h1 class="font-sans text-xl font-bold tracking-tight text-foreground">
          NetWeave
        </h1>
        <span
          class="rounded border border-border/80 bg-secondary/80 px-1.5 py-0.5 font-mono text-[9px] font-semibold text-muted-foreground uppercase"
        >
          Rack IPAM
        </span>
      </div>
      <p class="mt-1 text-xs text-muted-foreground">
        Sign in to your homelab dashboard
      </p>
    </div>

    <!-- Server Offline Warning -->
    {#if !serverState.isOnline}
      <div
        class="mt-4 flex flex-col gap-2 rounded-lg border border-destructive/30 bg-destructive/10 p-3 text-xs text-destructive"
      >
        <div class="flex items-start gap-2.5">
          <WifiOff class="mt-0.5 size-4 shrink-0" />
          <div class="flex-1">
            <span class="block font-semibold">Server Unreachable</span>
            <span class="text-[11px] leading-tight text-destructive/90">
              Cannot connect to NetWeave backend. Ensure the backend process is
              running.
            </span>
          </div>
        </div>
        <div class="flex justify-end pt-1">
          <button
            type="button"
            onclick={handleRetryConnection}
            disabled={isCheckingHealth || serverState.isChecking}
            class="inline-flex cursor-pointer items-center gap-1 rounded border border-destructive/40 bg-card px-2.5 py-1 text-[11px] font-medium text-foreground hover:bg-secondary disabled:opacity-50"
          >
            <RefreshCw
              class="size-3 {isCheckingHealth || serverState.isChecking
                ? 'animate-spin'
                : ''}"
            />
            <span
              >{isCheckingHealth || serverState.isChecking
                ? "Checking..."
                : "Retry Connection"}</span
            >
          </button>
        </div>
      </div>
    {/if}

    <!-- Standard Error Alert -->
    {#if error && serverState.isOnline}
      <div
        class="mt-4 flex items-start gap-2 rounded-lg border border-destructive/30 bg-destructive/10 p-2.5 text-xs text-destructive"
      >
        <AlertCircle class="mt-0.5 size-4 shrink-0" />
        <span class="leading-relaxed">{error}</span>
      </div>
    {/if}

    <!-- Login Form -->
    <form onsubmit={handleSubmit} class="mt-5 space-y-3.5 font-sans text-xs">
      <div class="space-y-1">
        <Label for="login-username">
          <span class="font-medium text-foreground">Username</span>
        </Label>
        <Input
          id="login-username"
          required
          autocomplete="username"
          bind:value={username}
          placeholder="e.g. admin"
          class="font-sans"
        />
      </div>

      <div class="space-y-1">
        <div class="flex items-center justify-between">
          <Label for="login-password">
            <span class="font-medium text-foreground">Password</span>
          </Label>
          <button
            type="button"
            onclick={() => (showPassword = !showPassword)}
            class="inline-flex cursor-pointer items-center gap-1 text-[11px] text-muted-foreground hover:text-foreground"
            aria-label={showPassword ? "Hide password" : "Show password"}
          >
            {#if showPassword}
              <EyeOff class="size-3" />
              <span>Hide</span>
            {:else}
              <Eye class="size-3" />
              <span>Show</span>
            {/if}
          </button>
        </div>
        <Input
          id="login-password"
          type={showPassword ? "text" : "password"}
          required
          autocomplete="current-password"
          bind:value={password}
          placeholder="••••••••"
          class="font-sans"
        />
      </div>

      <Button
        type="submit"
        class="mt-2 w-full font-sans font-medium"
        size="sm"
        disabled={isSubmitting}
      >
        {#if isSubmitting}
          <RefreshCw class="mr-1.5 size-3.5 animate-spin" />
          <span>Signing in...</span>
        {:else}
          <LogIn class="mr-1.5 size-3.5" />
          <span>Sign In</span>
        {/if}
      </Button>
    </form>

    <!-- OIDC SSO Section -->
    {#if oidcEnabled}
      <div class="relative my-4 flex items-center justify-center">
        <div class="w-full border-t border-border"></div>
        <span
          class="absolute bg-card px-2 font-sans text-[10px] tracking-wider text-muted-foreground uppercase"
        >
          or
        </span>
      </div>

      <Button
        type="button"
        variant="secondary"
        class="w-full font-sans font-medium"
        size="sm"
        onclick={handleOidcLogin}
      >
        <Shield class="mr-1.5 size-3.5 text-primary" />
        <span>Sign in with SSO</span>
      </Button>
    {/if}
  </div>
</div>
