<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import { QUICK_FILTERS } from "$lib/domain/quickFilter";
  import * as Select from "$lib/components/ui/select";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import { Button } from "$lib/components/ui/button";
  import { t } from "$lib/state/i18n.svelte";
  import {
    clearQuickFilters,
    quickFilterState,
    toggleQuickFilter,
  } from "$lib/state/quickFilter.svelte";
  import {
    applyLocalFeed,
    localFeedsState,
    openLocalFeedBuilder,
  } from "$lib/state/localFeeds.svelte";

  const localFeedItems = $derived([
    { value: "none", label: t("localFeeds.select") },
    ...localFeedsState.items.map((feed) => ({
      value: feed.id,
      label: feed.name,
    })),
  ]);
</script>

<div
  role="group"
  aria-label={t("quickFilter.barLabel")}
  class="flex flex-wrap items-center gap-1.5 border-b border-line px-6 py-2"
>
  <ToggleGroup.Root
    type="multiple"
    value={quickFilterState.active}
    onValueChange={(next) => {
      for (const filter of QUICK_FILTERS) {
        const had = quickFilterState.active.includes(filter.id);
        const has = next.includes(filter.id);
        if (had !== has) toggleQuickFilter(filter.id);
      }
    }}
    variant="outline"
    size="sm"
    class="flex-wrap"
    aria-label={t("quickFilter.barLabel")}
  >
    {#each QUICK_FILTERS as filter (filter.id)}
      <ToggleGroup.Item value={filter.id}>
        {t(filter.labelKey)}
      </ToggleGroup.Item>
    {/each}
  </ToggleGroup.Root>
  {#if localFeedsState.items.length > 0}
    <Select.Root
      type="single"
      value={quickFilterState.activeLocalFeedId ?? "none"}
      items={localFeedItems}
      onValueChange={(value) => {
        if (value && value !== "none") applyLocalFeed(value);
        else clearQuickFilters();
      }}
    >
      <Select.Trigger
        size="sm"
        class="w-44"
        aria-label={t("localFeeds.select")}
        title={t("localFeeds.select")}
      >
        <Select.Value />
      </Select.Trigger>
      <Select.Content>
        <Select.Group>
          <Select.Item value="none" label={t("localFeeds.select")}>
            {t("localFeeds.select")}
          </Select.Item>
          {#each localFeedsState.items as feed (feed.id)}
            <Select.Item value={feed.id} label={feed.name}>
              {feed.name}
            </Select.Item>
          {/each}
        </Select.Group>
      </Select.Content>
    </Select.Root>
  {/if}
  <Button
    type="button"
    variant="ghost"
    size="icon-sm"
    onclick={openLocalFeedBuilder}
    aria-label={t("localFeeds.new")}
    title={t("localFeeds.new")}
  >
    <Plus />
  </Button>
  {#if quickFilterState.active.length > 0}
    <Button
      type="button"
      variant="ghost"
      size="sm"
      onclick={clearQuickFilters}
      class="ml-auto"
    >
      {t("quickFilter.clear")}
    </Button>
  {/if}
</div>
