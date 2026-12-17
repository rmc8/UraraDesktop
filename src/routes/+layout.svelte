<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import { setLucideProps } from "@lucide/svelte/context";
  import { initDeck } from "$lib/deck.svelte";
  import { initI18n } from "$lib/i18n.svelte";
  import { initAuthListener } from "$lib/auth.svelte";
  import { initLayout } from "$lib/layout.svelte";
  import { initMenuEvents } from "$lib/menuEvents.svelte";
  import { initSidebar } from "$lib/sidebar.svelte";
  import { initShortcuts } from "$lib/shortcuts.svelte";
  import { initTheme } from "$lib/theme.svelte";

  setLucideProps({ size: 16, strokeWidth: 1.5 });

  let { children } = $props();

  onMount(() => {
    initI18n();
    initLayout();
    initSidebar();
    initDeck();
    initTheme();
    const teardownShortcuts = initShortcuts();
    const teardownMenu = initMenuEvents();
    void initAuthListener();
    return () => {
      teardownShortcuts();
      teardownMenu();
    };
  });
</script>

{@render children()}
