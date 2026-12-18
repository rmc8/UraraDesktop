<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";
  import Columns3 from "@lucide/svelte/icons/columns-3";
  import LayoutGrid from "@lucide/svelte/icons/layout-grid";
  import List from "@lucide/svelte/icons/list";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import { layout, type LayoutMode } from "$lib/state/layout.svelte";
  import { deckDisplay, setDeckDisplayMode } from "$lib/state/deck.svelte";
  import type { DeckDisplayMode } from "$lib/domain/deckModel";
  import { switchLayout } from "$lib/state/navigation.svelte";
  import { t } from "$lib/state/i18n.svelte";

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

  function setLayoutMode(value: string): void {
    if (value === "single" || value === "deck") switchLayout(value);
  }

  function setDisplayMode(value: string): void {
    if (value === "columns" || value === "tiles") setDeckDisplayMode(value);
  }
</script>

{#if compact}
  <div class="flex flex-col gap-1">
    <ToggleGroup.Root
      type="single"
      value={layout.mode}
      onValueChange={setLayoutMode}
      orientation="vertical"
      variant="default"
      size="sm"
      class="w-full"
      aria-label={t("layout.label")}
    >
      {#each modes as mode (mode.id)}
        {@const ModeIcon = mode.icon}
        <ToggleGroup.Item
          value={mode.id}
          aria-label={t(mode.labelKey)}
          title={t(mode.labelKey)}
          class="w-full"
        >
          <ModeIcon />
        </ToggleGroup.Item>
      {/each}
    </ToggleGroup.Root>
    {#if layout.mode === "deck"}
      <ToggleGroup.Root
        type="single"
        value={deckDisplay.mode}
        onValueChange={setDisplayMode}
        orientation="vertical"
        variant="default"
        size="sm"
        class="mt-1 w-full border-t border-line pt-1"
        aria-label={t("layout.deckDisplay")}
      >
        {#each displayModes as mode (mode.id)}
          {@const ModeIcon = mode.icon}
          <ToggleGroup.Item
            value={mode.id}
            aria-label={t(mode.labelKey)}
            title={t(mode.labelKey)}
            class="w-full"
          >
            <ModeIcon />
          </ToggleGroup.Item>
        {/each}
      </ToggleGroup.Root>
    {/if}
  </div>
{:else}
  <div class="flex flex-col gap-1.5">
    <span class="px-3 text-xs text-ink-faint">{t("layout.label")}</span>
    <ToggleGroup.Root
      type="single"
      value={layout.mode}
      onValueChange={setLayoutMode}
      variant="outline"
      size="sm"
      class="w-full"
      aria-label={t("layout.label")}
    >
      {#each modes as mode (mode.id)}
        {@const ModeIcon = mode.icon}
        <ToggleGroup.Item
          value={mode.id}
          class="flex-1 gap-1.5"
        >
          <ModeIcon />
          {t(mode.labelKey)}
        </ToggleGroup.Item>
      {/each}
    </ToggleGroup.Root>
    {#if layout.mode === "deck"}
      <ToggleGroup.Root
        type="single"
        value={deckDisplay.mode}
        onValueChange={setDisplayMode}
        variant="outline"
        size="sm"
        class="w-full"
        aria-label={t("layout.deckDisplay")}
      >
        {#each displayModes as mode (mode.id)}
          {@const ModeIcon = mode.icon}
          <ToggleGroup.Item value={mode.id} class="flex-1 gap-1.5">
            <ModeIcon />
            {t(mode.labelKey)}
          </ToggleGroup.Item>
        {/each}
      </ToggleGroup.Root>
    {/if}
  </div>
{/if}
