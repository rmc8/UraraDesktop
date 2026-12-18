<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import Monitor from "@lucide/svelte/icons/monitor";
  import Moon from "@lucide/svelte/icons/moon";
  import Sun from "@lucide/svelte/icons/sun";
  import type { LucideIcon } from "@lucide/svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { t } from "$lib/state/i18n.svelte";
  import {
    ACCENT_IDS,
    accentPalette,
    MAX_FONT_SCALE,
    MIN_FONT_SCALE,
    setAccentColor,
    setFontScale,
    setThemePreference,
    theme,
    type AccentTarget,
    type ThemePreference,
  } from "$lib/state/theme.svelte";
  import { cn } from "$lib/domain/utils";

  let { open = $bindable(false) }: { open?: boolean } = $props();

  let editing = $state<AccentTarget>("light");
  const accentTargets: AccentTarget[] = ["light", "dark"];

  const themeModes: {
    id: ThemePreference;
    icon: LucideIcon;
    labelKey: string;
  }[] = [
    { id: "system", icon: Monitor, labelKey: "theme.system" },
    { id: "light", icon: Sun, labelKey: "theme.light" },
    { id: "dark", icon: Moon, labelKey: "theme.dark" },
  ];

  $effect(() => {
    if (open) editing = theme.mode;
  });

  const currentAccent = $derived(
    editing === "light" ? theme.lightAccent : theme.darkAccent,
  );

  function selectTarget(target: AccentTarget) {
    editing = target;
  }

  function resetFontSize() {
    setFontScale(1);
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("medium")}>
    <Dialog.Header>
      <Dialog.Title>{t("theme.settingsTitle")}</Dialog.Title>
    </Dialog.Header>

    <div class="grid min-h-0 min-w-0 flex-1 content-start gap-6 overflow-y-auto md:grid-cols-2">
      <div class="flex min-w-0 flex-col gap-6">
        <section class="flex flex-col gap-2">
          <span class="text-xs font-medium text-ink-muted">
            {t("theme.mode")}
          </span>
          <div
            class="grid grid-cols-3 gap-1 rounded-lg border border-line bg-panel-2 p-1"
            role="group"
            aria-label={t("theme.mode")}
          >
            {#each themeModes as mode}
              {@const ModeIcon = mode.icon}
              <button
                type="button"
                aria-pressed={theme.preference === mode.id}
                onclick={() => setThemePreference(mode.id)}
                class={cn(
                  "flex h-8 items-center justify-center gap-1.5 rounded-md px-2 text-xs transition-colors",
                  theme.preference === mode.id
                    ? "bg-brand-soft font-medium text-brand"
                    : "text-ink-muted hover:bg-canvas hover:text-ink",
                )}
              >
                <ModeIcon />
                {t(mode.labelKey)}
              </button>
            {/each}
          </div>
        </section>

        <section class="flex flex-col gap-2">
          <div class="flex items-center justify-between gap-2">
            <span class="text-xs font-medium text-ink-muted">
              {t("theme.fontSize")}
            </span>
            <div class="flex items-center gap-2">
              <span class="font-mono text-xs tabular-nums text-brand">
                {Math.round(theme.fontScale * 100)}%
              </span>
              {#if theme.fontScale !== 1}
                <Button
                  variant="ghost"
                  size="sm"
                  onclick={resetFontSize}
                  class="h-6 rounded-md px-2 text-xs font-normal text-ink-muted hover:bg-panel-2 hover:text-ink"
                >
                  {t("theme.resetFontSize")}
                </Button>
              {/if}
            </div>
          </div>
          <input
            type="range"
            min={MIN_FONT_SCALE}
            max={MAX_FONT_SCALE}
            step="0.05"
            value={theme.fontScale}
            oninput={(event) =>
              setFontScale(Number(event.currentTarget.value))}
            aria-label={t("theme.fontSize")}
            class="w-full cursor-pointer"
            style="accent-color: var(--u-brand);"
          />
          <div
            class="flex justify-between font-mono text-[10px] tabular-nums text-ink-faint"
          >
            <span>85%</span>
            <span>130%</span>
          </div>
        </section>
      </div>

      <section class="flex min-w-0 flex-col gap-2">
        <div class="flex items-center justify-between gap-2">
          <span class="text-xs font-medium text-ink-muted">
            {t("theme.accent")}
          </span>
          <div
            class="flex gap-0.5 rounded-lg border border-line bg-panel-2 p-0.5"
            role="group"
            aria-label={t("theme.accent")}
          >
            {#each accentTargets as target}
              <button
                type="button"
                aria-pressed={editing === target}
                onclick={() => selectTarget(target)}
                class={cn(
                  "h-6 rounded-md px-2.5 text-xs transition-colors",
                  editing === target
                    ? "bg-brand-soft font-medium text-brand"
                    : "text-ink-muted hover:bg-canvas hover:text-ink",
                )}
              >
                {target === "light" ? t("theme.light") : t("theme.dark")}
              </button>
            {/each}
          </div>
        </div>

        <div class="grid grid-cols-7 gap-2">
          {#each ACCENT_IDS as id}
            {@const colors = accentPalette(id, editing)}
            {@const selected = currentAccent === id}
            {@const label = t(`theme.color.${id}`)}
            <button
              type="button"
              aria-label={label}
              aria-pressed={selected}
              title={label}
              onclick={() => setAccentColor(editing, id)}
              class={cn(
                "grid aspect-square place-items-center rounded-full border transition-transform hover:scale-105",
                selected && "ring-2 ring-brand ring-offset-2 ring-offset-popover",
              )}
              style={`background-color:${colors.primary};border-color:color-mix(in srgb, var(--u-ink) 18%, transparent);color:${colors.onPrimary};`}
            >
              {#if selected}
                <Check class="size-3.5" />
              {/if}
            </button>
          {/each}
        </div>
      </section>
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={() => (open = false)}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
