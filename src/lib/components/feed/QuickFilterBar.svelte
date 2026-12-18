<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import { QUICK_FILTERS } from "$lib/domain/quickFilter";
  import { t } from "$lib/state/i18n.svelte";
  import {
    clearQuickFilters,
    quickFilterState,
    toggleQuickFilter,
  } from "$lib/state/quickFilter.svelte";
  import { cn } from "$lib/domain/utils";
  import {
    applyLocalFeed,
    localFeedsState,
    openLocalFeedBuilder,
  } from "$lib/state/localFeeds.svelte";
</script>

<div
  role="group"
  aria-label={t("quickFilter.barLabel")}
  class="flex flex-wrap items-center gap-1.5 border-b border-line px-6 py-2"
>
  {#each QUICK_FILTERS as filter (filter.id)}
    {@const active = quickFilterState.active.includes(filter.id)}
    <button
      type="button"
      aria-pressed={active}
      onclick={() => toggleQuickFilter(filter.id)}
      class={cn(
        "h-7 rounded-md border px-2.5 text-xs transition-colors",
        active
          ? "border-brand bg-brand-soft text-brand"
          : "border-line bg-panel text-ink-muted hover:text-ink",
      )}
    >
      {t(filter.labelKey)}
    </button>
  {/each}
  {#if localFeedsState.items.length > 0}
    <select
      value={quickFilterState.activeLocalFeedId ?? ""}
      aria-label={t("localFeeds.select")}
      title={t("localFeeds.select")}
      onchange={(event) => {
        const value = event.currentTarget.value;
        if (value) applyLocalFeed(value);
        else clearQuickFilters();
      }}
      class="h-7 cursor-pointer rounded-md border border-line bg-panel px-2 text-xs text-ink-muted outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
    >
      <option value="">{t("localFeeds.select")}</option>
      {#each localFeedsState.items as feed (feed.id)}
        <option value={feed.id}>{feed.name}</option>
      {/each}
    </select>
  {/if}
  <button
    type="button"
    onclick={openLocalFeedBuilder}
    aria-label={t("localFeeds.new")}
    title={t("localFeeds.new")}
    class="grid size-7 shrink-0 place-items-center rounded-md text-ink-faint transition-colors hover:bg-panel-2 hover:text-ink"
  >
    <Plus />
  </button>
  {#if quickFilterState.active.length > 0}
    <button
      type="button"
      onclick={clearQuickFilters}
      class="ml-auto h-7 rounded-md px-2 text-xs text-ink-faint transition-colors hover:text-ink"
    >
      {t("quickFilter.clear")}
    </button>
  {/if}
</div>
