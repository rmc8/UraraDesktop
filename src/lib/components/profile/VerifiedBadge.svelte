<script lang="ts">
  import BadgeCheck from "@lucide/svelte/icons/badge-check";
  import { cn } from "$lib/domain/utils";
  import { t } from "$lib/state/i18n.svelte";
  import { settingsState } from "$lib/state/settings.svelte";

  let { class: className = "" }: { class?: string } = $props();
</script>

{#if !settingsState.verification?.hideBadges}
  <span
    role="img"
    aria-label={t("profile.verified")}
    title={t("profile.verified")}
    class={cn("inline-flex shrink-0 items-center text-brand", className)}
  >
    <BadgeCheck />
  </span>
{/if}
