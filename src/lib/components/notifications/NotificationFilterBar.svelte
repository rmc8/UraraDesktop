<script lang="ts">
  import { t } from "$lib/state/i18n.svelte";
  import { notificationFilter } from "$lib/state/notifications.svelte";

  const options = [
    { id: "all", labelKey: "notifications.filterAll" },
    { id: "mentions", labelKey: "notifications.filterMentions" },
  ] as const;
</script>

<div
  class="flex shrink-0 items-center gap-1 border-b border-line px-3 py-1.5"
  role="group"
  aria-label={t("notifications.filterLabel")}
>
  {#each options as option (option.id)}
    {@const active = notificationFilter.value === option.id}
    <button
      type="button"
      aria-pressed={active}
      onclick={() => (notificationFilter.value = option.id)}
      class={[
        "h-7 rounded-lg border px-2.5 text-xs transition-colors",
        active
          ? "border-line bg-panel-2 font-medium text-ink"
          : "border-transparent text-ink-muted hover:bg-panel-2 hover:text-ink",
      ]}
    >
      {t(option.labelKey)}
    </button>
  {/each}
</div>
