<script lang="ts">
  import { QUICK_FILTERS } from "$lib/domain/quickFilter";
  import { t } from "$lib/state/i18n.svelte";
  import {
    clearQuickFilters,
    quickFilterState,
    toggleQuickFilter,
  } from "$lib/state/quickFilter.svelte";
  import { cn } from "$lib/domain/utils";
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
