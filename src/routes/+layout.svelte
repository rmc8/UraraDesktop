<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import { setLucideProps } from "@lucide/svelte/context";
  import { initI18n } from "$lib/i18n.svelte";
  import { initLayout } from "$lib/layout.svelte";
  import { initTheme } from "$lib/theme.svelte";

  setLucideProps({ size: 16, strokeWidth: 1.5 });

  let { children } = $props();

  onMount(() => {
    initI18n();
    initLayout();
    initTheme();
  });
</script>

{@render children()}
