<script lang="ts">
  import { Command, Dialog } from "bits-ui";
  import { router } from "@/lib/router.svelte";
  import { auth } from "@/lib/auth.svelte";
  import { setMode } from "mode-watcher";
  import {
    Search,
    LayoutDashboard,
    Server,
    Network,
    Zap,
    Settings2,
    Users,
    Settings,
    Moon,
    Sun,
    Laptop,
    ArrowRight,
  } from "@lucide/svelte";

  interface Props {
    open?: boolean;
  }

  let { open = $bindable(false) }: Props = $props();

  function handleKeydown(e: KeyboardEvent) {
    if ((e.metaKey || e.ctrlKey) && e.key === "k") {
      e.preventDefault();
      open = !open;
    }
  }

  function navigateTo(path: string) {
    open = false;
    router.navigate(path);
  }

  function changeTheme(theme: "dark" | "light" | "system") {
    open = false;
    setMode(theme);
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<Dialog.Root bind:open>
  <Dialog.Portal>
    <Dialog.Overlay
      class="fixed inset-0 z-50 bg-black/75 backdrop-blur-xs transition-opacity duration-150 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:animate-in data-[state=open]:fade-in-0"
    />
    <Dialog.Content
      class="fixed top-1/3 left-1/2 z-50 w-[calc(100%-2rem)] max-w-lg -translate-x-1/2 -translate-y-1/2 overflow-hidden rounded-xl border border-border bg-card p-0 shadow-2xl transition-all duration-150 outline-none data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-95 data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-95"
    >
      <Dialog.Title class="sr-only">Command Palette</Dialog.Title>
      <Dialog.Description class="sr-only"
        >Jump to pages or switch interface theme</Dialog.Description
      >
      <Command.Root
        class="flex h-full w-full flex-col overflow-hidden rounded-xl bg-card text-foreground"
      >
        <div class="flex items-center border-b border-border px-3">
          <Search class="mr-2 size-4 shrink-0 text-muted-foreground" />
          <Command.Input
            placeholder="Type a command or search..."
            class="flex h-11 w-full rounded-md bg-transparent py-3 text-xs outline-none placeholder:text-muted-foreground/70 disabled:cursor-not-allowed disabled:opacity-50"
          />
          <kbd
            class="pointer-events-none hidden h-5 items-center gap-1 rounded border border-border bg-secondary px-1.5 font-mono text-[10px] font-medium text-muted-foreground select-none sm:inline-flex"
          >
            ESC
          </kbd>
        </div>

        <Command.List class="max-h-80 overflow-y-auto p-2 font-sans text-xs">
          <Command.Empty class="py-6 text-center text-xs text-muted-foreground">
            No results found.
          </Command.Empty>

          <Command.Group class="overflow-hidden p-1 text-muted-foreground">
            <Command.GroupHeading
              class="px-2 py-1.5 text-[10px] font-semibold tracking-wider text-muted-foreground/70 uppercase"
            >
              Navigation
            </Command.GroupHeading>
            <Command.GroupItems>
              <Command.Item
                onSelect={() => navigateTo("/dashboard")}
                class="flex cursor-pointer items-center justify-between rounded-md px-2.5 py-1.5 text-xs text-foreground transition-colors outline-none select-none hover:bg-secondary focus:bg-secondary data-[selected]:bg-secondary"
              >
                <div class="flex items-center gap-2">
                  <LayoutDashboard class="size-4 text-primary" />
                  <span>Dashboard</span>
                </div>
                <ArrowRight class="size-3 text-muted-foreground" />
              </Command.Item>

              {#if auth.isAdmin}
                <Command.Item
                  onSelect={() => navigateTo("/devices")}
                  class="flex cursor-pointer items-center justify-between rounded-md px-2.5 py-1.5 text-xs text-foreground transition-colors outline-none select-none hover:bg-secondary focus:bg-secondary data-[selected]:bg-secondary"
                >
                  <div class="flex items-center gap-2">
                    <Server class="size-4 text-muted-foreground" />
                    <span>Devices & Hardware</span>
                  </div>
                  <ArrowRight class="size-3 text-muted-foreground" />
                </Command.Item>

                <Command.Item
                  onSelect={() => navigateTo("/networks")}
                  class="flex cursor-pointer items-center justify-between rounded-md px-2.5 py-1.5 text-xs text-foreground transition-colors outline-none select-none hover:bg-secondary focus:bg-secondary data-[selected]:bg-secondary"
                >
                  <div class="flex items-center gap-2">
                    <Network class="size-4 text-muted-foreground" />
                    <span>Networks & IPAM</span>
                  </div>
                  <ArrowRight class="size-3 text-muted-foreground" />
                </Command.Item>

                <Command.Item
                  onSelect={() => navigateTo("/services")}
                  class="flex cursor-pointer items-center justify-between rounded-md px-2.5 py-1.5 text-xs text-foreground transition-colors outline-none select-none hover:bg-secondary focus:bg-secondary data-[selected]:bg-secondary"
                >
                  <div class="flex items-center gap-2">
                    <Zap class="size-4 text-muted-foreground" />
                    <span>Application Services</span>
                  </div>
                  <ArrowRight class="size-3 text-muted-foreground" />
                </Command.Item>

                <Command.Item
                  onSelect={() => navigateTo("/integrations")}
                  class="flex cursor-pointer items-center justify-between rounded-md px-2.5 py-1.5 text-xs text-foreground transition-colors outline-none select-none hover:bg-secondary focus:bg-secondary data-[selected]:bg-secondary"
                >
                  <div class="flex items-center gap-2">
                    <Settings2 class="size-4 text-muted-foreground" />
                    <span>Integrations (Proxmox, AdGuard)</span>
                  </div>
                  <ArrowRight class="size-3 text-muted-foreground" />
                </Command.Item>

                <Command.Item
                  onSelect={() => navigateTo("/users")}
                  class="flex cursor-pointer items-center justify-between rounded-md px-2.5 py-1.5 text-xs text-foreground transition-colors outline-none select-none hover:bg-secondary focus:bg-secondary data-[selected]:bg-secondary"
                >
                  <div class="flex items-center gap-2">
                    <Users class="size-4 text-muted-foreground" />
                    <span>Users & Permissions</span>
                  </div>
                  <ArrowRight class="size-3 text-muted-foreground" />
                </Command.Item>

                <Command.Item
                  onSelect={() => navigateTo("/settings")}
                  class="flex cursor-pointer items-center justify-between rounded-md px-2.5 py-1.5 text-xs text-foreground transition-colors outline-none select-none hover:bg-secondary focus:bg-secondary data-[selected]:bg-secondary"
                >
                  <div class="flex items-center gap-2">
                    <Settings class="size-4 text-muted-foreground" />
                    <span>Settings & Preferences</span>
                  </div>
                  <ArrowRight class="size-3 text-muted-foreground" />
                </Command.Item>
              {/if}
            </Command.GroupItems>
          </Command.Group>

          <Command.Separator class="my-1.5 h-px bg-border" />

          <Command.Group class="overflow-hidden p-1 text-muted-foreground">
            <Command.GroupHeading
              class="px-2 py-1.5 text-[10px] font-semibold tracking-wider text-muted-foreground/70 uppercase"
            >
              Chassis Theme
            </Command.GroupHeading>
            <Command.GroupItems>
              <Command.Item
                onSelect={() => changeTheme("dark")}
                class="flex cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-xs text-foreground transition-colors outline-none select-none hover:bg-secondary focus:bg-secondary data-[selected]:bg-secondary"
              >
                <Moon class="size-4 text-muted-foreground" />
                <span>Switch to Dark Theme</span>
              </Command.Item>
              <Command.Item
                onSelect={() => changeTheme("light")}
                class="flex cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-xs text-foreground transition-colors outline-none select-none hover:bg-secondary focus:bg-secondary data-[selected]:bg-secondary"
              >
                <Sun class="size-4 text-muted-foreground" />
                <span>Switch to Light Theme</span>
              </Command.Item>
              <Command.Item
                onSelect={() => changeTheme("system")}
                class="flex cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-xs text-foreground transition-colors outline-none select-none hover:bg-secondary focus:bg-secondary data-[selected]:bg-secondary"
              >
                <Laptop class="size-4 text-muted-foreground" />
                <span>Sync with System Preference</span>
              </Command.Item>
            </Command.GroupItems>
          </Command.Group>
        </Command.List>

        <div
          class="flex items-center justify-between border-t border-border bg-secondary/30 px-3 py-2 font-mono text-[10px] text-muted-foreground select-none"
        >
          <span
            >Navigate with <kbd
              class="rounded border border-border bg-secondary px-1">↑</kbd
            >
            <kbd class="rounded border border-border bg-secondary px-1">↓</kbd
            ></span
          >
          <span
            >Select with <kbd
              class="rounded border border-border bg-secondary px-1">↵</kbd
            ></span
          >
        </div>
      </Command.Root>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
