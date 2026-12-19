<script lang="ts">
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ListFilter from "@lucide/svelte/icons/list-filter";
  import { Button } from "$lib/components/ui/button";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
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

  const current = $derived(
    options.find((option) => option.id === notificationFilter.value) ??
      options[0],
  );
</script>

<div
  class={[
    "flex shrink-0 items-center border-b border-line py-1.5",
    compact ? "px-4" : "mx-auto w-full max-w-content px-6",
  ]}
>
  <DropdownMenu.Root>
    <DropdownMenu.Trigger>
      {#snippet child({ props })}
        <Button
          {...props}
          variant="outline"
          size="sm"
          aria-label={t("notifications.filterLabel")}
          class="h-8 gap-1.5 rounded-lg border-line px-2.5 text-xs font-normal text-ink hover:bg-panel-2"
        >
          <ListFilter class="text-ink-muted" />
          <span>{t(current.labelKey)}</span>
          <ChevronDown class="text-ink-muted" />
        </Button>
      {/snippet}
    </DropdownMenu.Trigger>
    <DropdownMenu.Content align="start" class="w-44">
      <DropdownMenu.RadioGroup
        value={notificationFilter.value}
        onValueChange={(value) => {
          if (value) notificationFilter.value = value as NotificationFilter;
        }}
      >
        {#each options as option (option.id)}
          <DropdownMenu.RadioItem value={option.id} closeOnSelect>
            {t(option.labelKey)}
          </DropdownMenu.RadioItem>
        {/each}
      </DropdownMenu.RadioGroup>
    </DropdownMenu.Content>
  </DropdownMenu.Root>
</div>
