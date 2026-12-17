<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";
  import Columns3 from "@lucide/svelte/icons/columns-3";
  import List from "@lucide/svelte/icons/list";
  import { layout, setLayout, type LayoutMode } from "$lib/layout.svelte";
  import { t } from "$lib/i18n.svelte";
  import { cn } from "$lib/utils";

  const modes: { id: LayoutMode; icon: LucideIcon; labelKey: string }[] = [
    { id: "single", icon: List, labelKey: "layout.single" },
    { id: "deck", icon: Columns3, labelKey: "layout.deck" },
  ];
</script>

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
        onclick={() => setLayout(mode.id)}
        aria-pressed={layout.mode === mode.id}
        class={cn(
          "flex h-8 flex-1 items-center justify-center gap-1.5 rounded-md px-2 text-xs transition-colors",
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
</div>
