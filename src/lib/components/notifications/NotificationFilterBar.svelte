<script lang="ts">
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import type { NotificationFilter } from "$lib/domain/notificationGroups";
  import { t } from "$lib/state/i18n.svelte";
  import { notificationFilter } from "$lib/state/notifications.svelte";

  let { compact = false }: { compact?: boolean } = $props();

  const options = [
    { id: "all", labelKey: "notifications.filterAll" },
    { id: "mentions", labelKey: "notifications.filterMentions" },
    { id: "likes", labelKey: "notifications.filterLikes" },
    { id: "reposts", labelKey: "notifications.filterReposts" },
    { id: "follows", labelKey: "notifications.filterFollows" },
  ] as const;
</script>

<div
  class="flex shrink-0 border-b border-line"
  role="group"
  aria-label={t("notifications.filterLabel")}
>
  <ToggleGroup.Root
    type="single"
    value={notificationFilter.value}
    onValueChange={(value) => {
      if (value) notificationFilter.value = value as NotificationFilter;
    }}
    variant="outline"
    size="sm"
    class={compact
      ? "flex-wrap px-4 py-1.5"
      : "mx-auto w-full max-w-content flex-wrap px-6 py-1.5"}
  >
    {#each options as option (option.id)}
      <ToggleGroup.Item
        value={option.id}
        aria-label={t(option.labelKey)}
      >
        {t(option.labelKey)}
      </ToggleGroup.Item>
    {/each}
  </ToggleGroup.Root>
</div>
