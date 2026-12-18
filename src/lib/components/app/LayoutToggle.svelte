<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";
  import Columns3 from "@lucide/svelte/icons/columns-3";
  import LayoutGrid from "@lucide/svelte/icons/layout-grid";
  import List from "@lucide/svelte/icons/list";
  import { layout, type LayoutMode } from "$lib/state/layout.svelte";
  import { deckDisplay, setDeckDisplayMode } from "$lib/state/deck.svelte";
  import type { DeckDisplayMode } from "$lib/domain/deckModel";
  import { switchLayout } from "$lib/state/navigation.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { cn } from "$lib/domain/utils";

  let { compact = false }: { compact?: boolean } = $props();

  const modes: { id: LayoutMode; icon: LucideIcon; labelKey: string }[] = [
    { id: "single", icon: List, labelKey: "layout.single" },
    { id: "deck", icon: Columns3, labelKey: "layout.deck" },
  ];

  const displayModes: {
    id: DeckDisplayMode;
    icon: LucideIcon;
    labelKey: string;
  }[] = [
    { id: "columns", icon: Columns3, labelKey: "layout.deckColumns" },
    { id: "tiles", icon: LayoutGrid, labelKey: "layout.deckTiles" },
  ];
</script>

{#if compact}
  <div
    class="flex flex-col gap-1"
    role="group"
    aria-label={t("layout.label")}
  >
    {#each modes as mode}
      {@const ModeIcon = mode.icon}
      <button
        type="button"
        onclick={() => switchLayout(mode.id)}
        aria-pressed={layout.mode === mode.id}
        aria-label={t(mode.labelKey)}
        title={t(mode.labelKey)}
        class={cn(
          "grid h-8 w-full place-items-center rounded-lg transition-colors",
          layout.mode === mode.id
            ? "bg-brand-soft text-brand"
            : "text-ink-muted hover:bg-panel-2 hover:text-ink",
        )}
      >
        <ModeIcon />
      </button>
    {/each}
    {#if layout.mode === "deck"}
      <div class="mt-1 flex flex-col gap-1 border-t border-line pt-1">
        {#each displayModes as mode}
          {@const ModeIcon = mode.icon}
          <button
            type="button"
            onclick={() => setDeckDisplayMode(mode.id)}
            aria-pressed={deckDisplay.mode === mode.id}
            aria-label={t(mode.labelKey)}
            title={t(mode.labelKey)}
            class={cn(
              "grid h-8 w-full place-items-center rounded-lg transition-colors",
              deckDisplay.mode === mode.id
                ? "bg-brand-soft text-brand"
                : "text-ink-muted hover:bg-panel-2 hover:text-ink",
            )}
          >
            <ModeIcon />
          </button>
        {/each}
      </div>
    {/if}
  </div>
{:else}
  <div class="flex flex-col gap-1.5">
    <span class="px-3 text-xs text-ink-faint">{t("layout.label")}</span>
    <div
      class="flex gap-1 rounded-lg border border-line bg-panel-2 p-1"
      role="group"
      aria-label={t("layout.label")}
    >
      {#each modes as mode}
        {@const ModeIcon = mode.icon}
        <button
          type="button"
          onclick={() => switchLayout(mode.id)}
          aria-pressed={layout.mode === mode.id}
          class={cn(
            "flex h-8 flex-1 items-center justify-center gap-1.5 rounded px-2 text-xs transition-colors",
            layout.mode === mode.id
              ? "bg-brand-soft font-medium text-brand"
              : "text-ink-muted hover:bg-canvas hover:text-ink",
          )}
        >
          <ModeIcon />
          {t(mode.labelKey)}
        </button>
      {/each}
    </div>
    {#if layout.mode === "deck"}
      <div
        class="flex gap-1 rounded-lg border border-line bg-panel-2 p-1"
        role="group"
        aria-label={t("layout.deckDisplay")}
      >
        {#each displayModes as mode}
          {@const ModeIcon = mode.icon}
          <button
            type="button"
            onclick={() => setDeckDisplayMode(mode.id)}
            aria-pressed={deckDisplay.mode === mode.id}
            class={cn(
              "flex h-7 flex-1 items-center justify-center gap-1.5 rounded px-2 text-xs transition-colors",
              deckDisplay.mode === mode.id
                ? "bg-brand-soft font-medium text-brand"
                : "text-ink-muted hover:bg-canvas hover:text-ink",
            )}
          >
            <ModeIcon />
            {t(mode.labelKey)}
          </button>
        {/each}
      </div>
    {/if}
  </div>
{/if}
