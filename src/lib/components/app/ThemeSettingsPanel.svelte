<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import Monitor from "@lucide/svelte/icons/monitor";
  import Moon from "@lucide/svelte/icons/moon";
  import Sun from "@lucide/svelte/icons/sun";
  import type { LucideIcon } from "@lucide/svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Select from "$lib/components/ui/select";
  import Slider from "$lib/components/app/AccessibleSlider.svelte";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import {
    i18n,
    localeNames,
    setLocale,
    SUPPORTED_LOCALES,
    t,
    type Locale,
  } from "$lib/state/i18n.svelte";
  import {
    ACCENT_IDS,
    MAX_FONT_SCALE,
    MIN_FONT_SCALE,
    accentPalette,
    resetCustomAccent,
    setAccentColor,
    setCustomAccent,
    setFontScale,
    setThemePreference,
    theme,
    type AccentId,
    type AccentTarget,
    type ThemePreference,
  } from "$lib/state/theme.svelte";
  import { cn } from "$lib/domain/utils";

  let editing = $state<AccentTarget>(theme.mode);
  const accentTargets: AccentTarget[] = ["light", "dark"];
  const languageItems = $derived(
    SUPPORTED_LOCALES.map((locale) => ({
      value: locale,
      label: localeNames[locale],
    })),
  );

  const themeModes: {
    id: ThemePreference;
    icon: LucideIcon;
    labelKey: string;
  }[] = [
    { id: "system", icon: Monitor, labelKey: "theme.system" },
    { id: "light", icon: Sun, labelKey: "theme.light" },
    { id: "dark", icon: Moon, labelKey: "theme.dark" },
  ];

  const currentAccent = $derived(
    editing === "light" ? theme.lightAccent : theme.darkAccent,
  );
  const customAccent = $derived(
    editing === "light" ? theme.customLight : theme.customDark,
  );
  const effectiveColor = $derived(
    customAccent ?? accentPalette(currentAccent, editing).primary,
  );

  function selectTarget(target: AccentTarget) {
    editing = target;
  }

  function resetFontSize() {
    setFontScale(1);
  }
</script>

<div class="grid min-w-0 content-start gap-6 md:grid-cols-2">
  <div class="flex min-w-0 flex-col gap-6">
    <section class="flex flex-col gap-2">
      <span class="text-xs font-medium text-ink-muted">
        {t("theme.mode")}
      </span>
      <ToggleGroup.Root
        type="single"
        value={theme.preference}
        onValueChange={(value) => {
          if (value === "system" || value === "light" || value === "dark") {
            setThemePreference(value);
          }
        }}
        variant="outline"
        size="sm"
        class="w-full"
        aria-label={t("theme.mode")}
      >
        {#each themeModes as mode (mode.id)}
          {@const ModeIcon = mode.icon}
          <ToggleGroup.Item
            value={mode.id}
            aria-label={`${t("theme.mode")}: ${t(mode.labelKey)}`}
            class="flex h-8 flex-1 items-center gap-1.5"
          >
            <ModeIcon />
            {t(mode.labelKey)}
          </ToggleGroup.Item>
        {/each}
      </ToggleGroup.Root>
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
              class="h-7 rounded-md px-2 text-xs font-normal text-ink-muted hover:bg-panel-2 hover:text-ink"
            >
              {t("theme.resetFontSize")}
            </Button>
          {/if}
        </div>
      </div>
      <Slider
        type="single"
        min={MIN_FONT_SCALE}
        max={MAX_FONT_SCALE}
        step={0.05}
        value={theme.fontScale}
        onValueChange={(value) => setFontScale(value)}
        label={t("theme.fontSize")}
      />
      <div
        class="flex justify-between font-mono text-xs tabular-nums text-ink-faint"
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
      <ToggleGroup.Root
        type="single"
        value={editing}
        onValueChange={(value) => {
          if (value === "light" || value === "dark") {
            selectTarget(value);
          }
        }}
        variant="outline"
        size="sm"
        aria-label={t("theme.accent")}
      >
        {#each accentTargets as target (target)}
          <ToggleGroup.Item
            value={target}
            aria-label={`${t("theme.accent")}: ${target === "light" ? t("theme.light") : t("theme.dark")}`}
          >
            {target === "light" ? t("theme.light") : t("theme.dark")}
          </ToggleGroup.Item>
        {/each}
      </ToggleGroup.Root>
    </div>

    <ToggleGroup.Root
      type="single"
      value={currentAccent}
      onValueChange={(value) => setAccentColor(editing, value as AccentId)}
      spacing={4}
      class="grid grid-cols-6 gap-2"
      aria-label={t("theme.accent")}
    >
      {#each ACCENT_IDS as id (id)}
        {@const colors = accentPalette(id, editing)}
        {@const selected = currentAccent === id}
        {@const label = t(`theme.color.${id}`)}
        <ToggleGroup.Item
          value={id}
          aria-label={label}
          title={label}
          class={cn(
            "aspect-square h-auto w-full min-w-0 place-items-center rounded-full border p-0",
            selected && "ring-2 ring-brand ring-offset-2 ring-offset-popover",
          )}
          style={`background-color:${colors.primary};border-color:color-mix(in srgb, var(--u-ink) 18%, transparent);color:${colors.onPrimary};`}
        >
          {#if selected}
            <Check />
          {/if}
        </ToggleGroup.Item>
      {/each}
    </ToggleGroup.Root>

    <div
      class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
    >
      <div class="min-w-0">
        <div class="text-sm text-ink">{t("theme.customColor")}</div>
        <div class="text-xs text-ink-faint">{t("theme.customHint")}</div>
      </div>
      <div class="flex items-center gap-2">
        <input
          type="color"
          value={effectiveColor}
          aria-label={t("theme.customColor")}
          title={t("theme.customColor")}
          oninput={(event) =>
            setCustomAccent(editing, event.currentTarget.value)}
          class="h-8 w-10 cursor-pointer rounded-md border border-line bg-transparent p-0.5"
        />
        {#if customAccent}
          <Button
            variant="ghost"
            size="sm"
            onclick={() => resetCustomAccent(editing)}
            class="h-7 rounded-md px-2 text-xs font-normal text-ink-muted hover:bg-panel-2 hover:text-ink"
          >
            {t("theme.customReset")}
          </Button>
        {/if}
      </div>
    </div>
  </section>

  <section class="flex min-w-0 flex-col gap-2 md:col-span-2">
    <span class="text-xs font-medium text-ink-muted">
      {t("sidebar.language")}
    </span>
    <Select.Root
      type="single"
      value={i18n.locale}
      items={languageItems}
      onValueChange={(value) => setLocale(value as Locale)}
    >
      <Select.Trigger
        size="sm"
        aria-label={t("sidebar.language")}
        class="w-48 border-line"
      >
        <Select.Value />
      </Select.Trigger>
      <Select.Content>
        <Select.Group>
          {#each SUPPORTED_LOCALES as locale (locale)}
            <Select.Item value={locale} label={localeNames[locale]}>
              {localeNames[locale]}
            </Select.Item>
          {/each}
        </Select.Group>
      </Select.Content>
    </Select.Root>
  </section>
</div>
