<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import { setLucideProps } from "@lucide/svelte/context";
  import * as Tooltip from "$lib/components/ui/tooltip";
  import { initDeck } from "$lib/state/deck.svelte";
  import { initDesktopNotificationEvents } from "$lib/state/desktopNotifications.svelte";
  import { initI18n } from "$lib/state/i18n.svelte";
  import { initAuthListener } from "$lib/state/auth.svelte";
  import { initLayout } from "$lib/state/layout.svelte";
  import { initMenuEvents } from "$lib/state/menuEvents.svelte";
  import { initOnboarding } from "$lib/state/onboarding.svelte";
  import { initSidebar } from "$lib/state/sidebar.svelte";
  import { initShortcuts } from "$lib/state/shortcuts.svelte";
  import { startScheduledPostRunner } from "$lib/state/scheduledPosts.svelte";
  import { startBskyStatusPolling } from "$lib/state/status.svelte";
  import { initTheme } from "$lib/state/theme.svelte";
  import { initViewport } from "$lib/state/viewport.svelte";

  setLucideProps({ size: 16, strokeWidth: 1.5 });

  let { children } = $props();

  onMount(() => {
    initI18n();
    initOnboarding();
    initLayout();
    initSidebar();
    initDeck();
    initTheme();
    const teardownShortcuts = initShortcuts();
    const teardownMenu = initMenuEvents();
    const teardownNotifications = initDesktopNotificationEvents();
    const teardownScheduled = startScheduledPostRunner();
    const teardownStatus = startBskyStatusPolling();
    const teardownViewport = initViewport();
    void initAuthListener();
    return () => {
      teardownViewport();
      teardownStatus();
      teardownShortcuts();
      teardownMenu();
      teardownNotifications();
      teardownScheduled();
    };
  });
</script>

<Tooltip.Provider>
  {@render children()}
</Tooltip.Provider>
