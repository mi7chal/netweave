<script lang="ts">
  import AppLayout from "@/components/layout/AppLayout.svelte";
  import PageHeader from "@/components/layout/PageHeader.svelte";
  import Card from "@/components/ui/Card.svelte";
  import Switch from "@/components/ui/Switch.svelte";
  import { createResource, fetchApi } from "@/lib/api.svelte";
  import { appSettings } from "@/lib/settings.svelte";
  import type { SettingsResponse } from "@/lib/types";
  import { toast } from "svelte-sonner";
  import { userPrefersMode, setMode } from "mode-watcher";
  import { Sun, Moon, Laptop } from "@lucide/svelte";

  const settingsResource = createResource<SettingsResponse>("/api/settings");

  let homepagePublic = $state(false);
  let oidcAutoImport = $state(false);
  let isUpdating = $state(false);

  $effect(() => {
    if (settingsResource.data) {
      homepagePublic = settingsResource.data.homepage_public === "true";
      oidcAutoImport = settingsResource.data.oidc_auto_import === "true";
      appSettings.homepagePublic = homepagePublic;
    }
  });

  async function handleToggle(
    key: "homepage_public" | "oidc_auto_import",
    next: boolean
  ) {
    const prevHomepage = homepagePublic;
    const prevOidc = oidcAutoImport;

    if (key === "homepage_public") {
      homepagePublic = next;
      appSettings.homepagePublic = next;
    } else {
      oidcAutoImport = next;
    }

    isUpdating = true;
    try {
      await fetchApi("/api/settings", {
        method: "PUT",
        body: JSON.stringify({ [key]: next }),
      });
      toast.success("Settings updated");
    } catch {
      homepagePublic = prevHomepage;
      oidcAutoImport = prevOidc;
      appSettings.homepagePublic = prevHomepage;
    } finally {
      isUpdating = false;
    }
  }
</script>

<AppLayout>
  <div class="flex flex-col gap-6">
    <PageHeader
      title="Settings"
      description="Configure global application preferences, interface theme, and public dashboard access."
    />

    <div class="max-w-2xl space-y-5">
      <!-- Access & Visibility -->
      <Card class="p-5">
        <h2
          class="font-sans text-xs font-bold tracking-wider text-muted-foreground uppercase"
        >
          Access & Visibility
        </h2>

        <div class="mt-4">
          {#if settingsResource.error}
            <div
              class="flex items-center justify-between rounded-lg border border-destructive/30 bg-destructive/10 p-3 font-sans text-xs text-destructive"
            >
              <span
                >Failed to load settings: {settingsResource.error.message}</span
              >
              <button
                type="button"
                onclick={() => settingsResource.reload()}
                class="cursor-pointer font-semibold underline hover:opacity-80"
              >
                Retry
              </button>
            </div>
          {:else if settingsResource.loading && !settingsResource.data}
            <div
              class="h-12 w-full animate-pulse rounded bg-secondary/60"
            ></div>
          {:else}
            <div class="divide-y divide-border">
              <div class="flex items-start justify-between gap-3 pb-4">
                <div>
                  <span class="text-xs font-medium text-foreground"
                    >Public Homepage Portal</span
                  >
                  <p class="mt-0.5 text-[11px] text-muted-foreground">
                    Allow unauthenticated visitors to view public services on
                    the dashboard without logging in.
                  </p>
                </div>
                <Switch
                  checked={homepagePublic}
                  disabled={isUpdating}
                  onchange={() =>
                    handleToggle("homepage_public", !homepagePublic)}
                />
              </div>

              <div class="flex items-start justify-between gap-3 pt-4">
                <div>
                  <span class="text-xs font-medium text-foreground"
                    >OIDC Auto-Import</span
                  >
                  <p class="mt-0.5 text-[11px] text-muted-foreground">
                    Automatically provision new Viewer accounts on first sign-in
                    via your OIDC provider.
                  </p>
                </div>
                <Switch
                  checked={oidcAutoImport}
                  disabled={isUpdating}
                  onchange={() =>
                    handleToggle("oidc_auto_import", !oidcAutoImport)}
                />
              </div>
            </div>
          {/if}
        </div>
      </Card>

      <!-- Appearance & Chassis Theme -->
      <Card class="p-5">
        <h2
          class="font-sans text-xs font-bold tracking-wider text-muted-foreground uppercase"
        >
          Appearance & Chassis
        </h2>

        <div class="mt-4 flex items-center justify-between gap-4">
          <div>
            <span class="text-xs font-medium text-foreground"
              >Interface Theme</span
            >
            <p class="mt-0.5 text-[11px] text-muted-foreground">
              Select between dark gunmetal chassis, light clean instrument, or
              system match.
            </p>
          </div>

          <div
            class="flex items-center rounded-lg border border-border bg-secondary/50 p-1 text-xs"
          >
            {#each [{ id: "dark", label: "Dark", icon: Moon }, { id: "light", label: "Light", icon: Sun }, { id: "system", label: "System", icon: Laptop }] as t (t.id)}
              <button
                type="button"
                onclick={() => setMode(t.id as "dark" | "light" | "system")}
                class="flex cursor-pointer items-center gap-1.5 rounded-md px-2.5 py-1 text-xs font-medium transition-colors {userPrefersMode.current ===
                t.id
                  ? 'border border-border/80 bg-card font-semibold text-foreground shadow-2xs'
                  : 'text-muted-foreground hover:text-foreground'}"
              >
                <t.icon class="size-3.5" />
                <span>{t.label}</span>
              </button>
            {/each}
          </div>
        </div>
      </Card>
    </div>
  </div>
</AppLayout>
