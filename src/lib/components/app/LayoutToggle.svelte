<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";
  import Columns3 from "@lucide/svelte/icons/columns-3";
  import List from "@lucide/svelte/icons/list";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import { layout, type LayoutMode } from "$lib/state/layout.svelte";
  import { switchLayout } from "$lib/state/navigation.svelte";
  import { t } from "$lib/state/i18n.svelte";

  let { compact = false }: { compact?: boolean } = $props();

  const modes: { id: LayoutMode; icon: LucideIcon; labelKey: string }[] = [
    { id: "single", icon: List, labelKey: "layout.single" },
    { id: "deck", icon: Columns3, labelKey: "layout.deck" },
  ];

  function setLayoutMode(value: string): void {
    if (value === "single" || value === "deck") switchLayout(value);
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
  </div>
{/if}
