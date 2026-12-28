<script lang="ts">
  import { Loader2 } from "@lucide/svelte";

  $effect(() => {
    if (typeof window !== "undefined") {
      const search = window.location.search;
      window.location.href = `/api/auth/callback${search}`;
    }
  });
</script>

<div
  class="flex min-h-screen w-full flex-col items-center justify-center gap-4 bg-background text-foreground"
>
  <Loader2 class="size-6 animate-spin text-muted-foreground" />
  <p class="font-mono text-xs text-muted-foreground">
    Completing authentication...
  </p>
</div>
