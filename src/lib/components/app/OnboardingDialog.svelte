<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { layout, setLayout } from "$lib/state/layout.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import {
    completeOnboarding,
    onboardingUi,
  } from "$lib/state/onboarding.svelte";
  import { visibleShortcuts } from "$lib/state/shortcuts.svelte";
  import { setThemePreference, theme } from "$lib/state/theme.svelte";

  const totalSteps = 3;
  const shortcuts = $derived(visibleShortcuts().slice(0, 6));

  function handleOpenChange(open: boolean) {
    if (!open && onboardingUi.initialized && !onboardingUi.done) {
      completeOnboarding();
    }
  }

  const layoutOptions: { id: "single" | "deck"; labelKey: string }[] = [
    { id: "single", labelKey: "layout.single" },
    { id: "deck", labelKey: "layout.deck" },
  ];
  const themeOptions: { id: "system" | "light" | "dark"; labelKey: string }[] = [
    { id: "system", labelKey: "theme.system" },
    { id: "light", labelKey: "theme.light" },
    { id: "dark", labelKey: "theme.dark" },
  ];
</script>

<Dialog.Root bind:open={onboardingUi.open} onOpenChange={handleOpenChange}>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>
        {onboardingUi.step === 0
          ? t("onboarding.welcomeTitle")
          : onboardingUi.step === 1
            ? t("onboarding.setupTitle")
            : t("onboarding.shortcutsTitle")}
      </Dialog.Title>
      <Dialog.Description>
        {onboardingUi.step === 0
          ? t("onboarding.welcomeBody")
          : onboardingUi.step === 1
            ? t("onboarding.setupBody")
            : t("onboarding.shortcutsBody")}
      </Dialog.Description>
    </Dialog.Header>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-3 overflow-y-auto pr-1">
      {#if onboardingUi.step === 0}
        <ul class="flex flex-col gap-2 text-sm text-ink-muted">
          <li class="flex items-start gap-2">
            <Check class="mt-0.5 size-4 shrink-0 text-brand" />
            {t("onboarding.featureLayout")}
          </li>
          <li class="flex items-start gap-2">
            <Check class="mt-0.5 size-4 shrink-0 text-brand" />
            {t("onboarding.featureShortcuts")}
          </li>
          <li class="flex items-start gap-2">
            <Check class="mt-0.5 size-4 shrink-0 text-brand" />
            {t("onboarding.featureLocal")}
          </li>
        </ul>
      {:else if onboardingUi.step === 1}
        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("onboarding.layoutLabel")}
          </h2>
          <ToggleGroup.Root
            type="single"
            value={layout.mode}
            onValueChange={(value) => {
              if (value === "single" || value === "deck") setLayout(value);
            }}
            variant="outline"
            size="sm"
            class="w-full"
            aria-label={t("onboarding.layoutLabel")}
          >
            {#each layoutOptions as option (option.id)}
              <ToggleGroup.Item value={option.id} class="h-9 flex-1">
                {t(option.labelKey)}
              </ToggleGroup.Item>
            {/each}
          </ToggleGroup.Root>
        </section>
        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("theme.mode")}
          </h2>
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
            {#each themeOptions as option (option.id)}
              <ToggleGroup.Item value={option.id} class="h-9 flex-1">
                {t(option.labelKey)}
              </ToggleGroup.Item>
            {/each}
          </ToggleGroup.Root>
        </section>
      {:else}
        <ul class="flex flex-col gap-1.5">
          {#each shortcuts as shortcut (shortcut.id)}
            <li
              class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2 text-sm text-ink-muted"
            >
              <span class="min-w-0 truncate">{t(shortcut.labelKey)}</span>
              <span class="flex shrink-0 items-center gap-1">
                {#each shortcut.keys as key (key)}
                  <kbd class="keycap">{key}</kbd>
                {/each}
              </span>
            </li>
          {/each}
        </ul>
      {/if}
    </div>

    <Dialog.Footer>
      <div class="flex w-full items-center justify-between gap-2">
        <Button
          variant="ghost"
          size="sm"
          onclick={completeOnboarding}
          class="h-8 rounded-lg px-3 text-sm text-ink-muted hover:text-ink"
        >
          {t("onboarding.skip")}
        </Button>
        <div class="flex items-center gap-2">
          {#if onboardingUi.step > 0}
            <Button
              variant="outline"
              size="sm"
              onclick={() => (onboardingUi.step -= 1)}
              class="h-8 rounded-lg border-line px-3 text-sm"
            >
              {t("onboarding.back")}
            </Button>
          {/if}
          {#if onboardingUi.step < totalSteps - 1}
            <Button
              size="sm"
              onclick={() => (onboardingUi.step += 1)}
              class="h-8 rounded-lg px-3 text-sm font-medium"
            >
              {t("onboarding.next")}
            </Button>
          {:else}
            <Button
              size="sm"
              onclick={completeOnboarding}
              class="h-8 rounded-lg px-3 text-sm font-medium"
            >
              {t("onboarding.finish")}
            </Button>
          {/if}
        </div>
      </div>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
