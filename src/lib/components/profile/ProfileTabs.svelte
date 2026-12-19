<script lang="ts">
  import { profileTabs, type ProfileTab } from "$lib/domain/profileModel";
  import { t } from "$lib/state/i18n.svelte";
  import { localPrefs } from "$lib/state/localPrefs.svelte";
  import { cn } from "$lib/domain/utils";

  let {
    tab,
    onSelect,
    compact = false,
  }: {
    tab: ProfileTab;
    onSelect: (tab: ProfileTab) => void;
    compact?: boolean;
  } = $props();
</script>

<div
  role="tablist"
  aria-label={t("profile.tabsLabel")}
  class={cn(
    "flex items-center gap-1 overflow-x-auto overflow-y-hidden border-b border-line",
    localPrefs.hideHorizontalScrollbars && "hide-horizontal-scrollbar",
    compact ? "px-1" : "px-3",
  )}
>
  {#each profileTabs as item (item)}
    {@const active = tab === item}
    <button
      type="button"
      role="tab"
      aria-selected={active}
      onclick={() => onSelect(item)}
      class={cn(
        "relative shrink-0 whitespace-nowrap px-3 py-2.5 text-xs transition-colors",
        active
          ? "font-medium text-ink"
          : "text-ink-muted hover:text-ink",
      )}
    >
      {t(`profile.tab.${item}`)}
      {#if active}
        <span
          class="absolute inset-x-2 -bottom-px h-0.5 rounded-full bg-brand"
          aria-hidden="true"
        ></span>
      {/if}
    </button>
  {/each}
</div>
