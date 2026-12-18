<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { layout, setLayout } from "$lib/state/layout.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import {
    completeOnboarding,
    onboardingUi,
  } from "$lib/state/onboarding.svelte";
  import { visibleShortcuts } from "$lib/state/shortcuts.svelte";
  import { setThemePreference, theme } from "$lib/state/theme.svelte";
  import { cn } from "$lib/domain/utils";

  let step = $state(0);
  const totalSteps = 3;
  const shortcuts = $derived(visibleShortcuts().slice(0, 6));

  $effect(() => {
    if (onboardingUi.open) step = 0;
  });

  $effect(() => {
    if (
      onboardingUi.initialized &&
      !onboardingUi.open &&
      !onboardingUi.done
    ) {
      completeOnboarding();
    }
  });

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

<Dialog.Root bind:open={onboardingUi.open}>
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>
        {step === 0
          ? t("onboarding.welcomeTitle")
          : step === 1
            ? t("onboarding.setupTitle")
            : t("onboarding.shortcutsTitle")}
      </Dialog.Title>
      <Dialog.Description>
        {step === 0
          ? t("onboarding.welcomeBody")
          : step === 1
            ? t("onboarding.setupBody")
            : t("onboarding.shortcutsBody")}
      </Dialog.Description>
    </Dialog.Header>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-3 overflow-y-auto pr-1">
      {#if step === 0}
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
      {:else if step === 1}
        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("onboarding.layoutLabel")}
          </h2>
          <div
            class="grid grid-cols-2 gap-1 rounded-lg border border-line bg-panel-2 p-1"
            role="group"
            aria-label={t("onboarding.layoutLabel")}
          >
            {#each layoutOptions as option (option.id)}
              <button
                type="button"
                aria-pressed={layout.mode === option.id}
                onclick={() => setLayout(option.id)}
                class={cn(
                  "h-9 rounded-md px-2 text-xs transition-colors",
                  layout.mode === option.id
                    ? "bg-brand-soft font-medium text-brand"
                    : "text-ink-muted hover:bg-canvas hover:text-ink",
                )}
              >
                {t(option.labelKey)}
              </button>
            {/each}
          </div>
        </section>
        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("theme.mode")}
          </h2>
          <div
            class="grid grid-cols-3 gap-1 rounded-lg border border-line bg-panel-2 p-1"
            role="group"
            aria-label={t("theme.mode")}
          >
            {#each themeOptions as option (option.id)}
              <button
                type="button"
                aria-pressed={theme.preference === option.id}
                onclick={() => setThemePreference(option.id)}
                class={cn(
                  "h-9 rounded-md px-2 text-xs transition-colors",
                  theme.preference === option.id
                    ? "bg-brand-soft font-medium text-brand"
                    : "text-ink-muted hover:bg-canvas hover:text-ink",
                )}
              >
                {t(option.labelKey)}
              </button>
            {/each}
          </div>
        </section>
      {:else}
        <ul class="flex flex-col gap-1.5">
          {#each shortcuts as shortcut (shortcut.id)}
            <li
              class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2 text-sm text-ink-muted"
            >
              <span class="min-w-0 truncate">{t(shortcut.labelKey)}</span>
              <span class="flex shrink-0 items-center gap-1">
                {#each shortcut.keys as key}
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
          {#if step > 0}
            <Button
              variant="outline"
              size="sm"
              onclick={() => (step -= 1)}
              class="h-8 rounded-lg border-line px-3 text-sm"
            >
              {t("onboarding.back")}
            </Button>
          {/if}
          {#if step < totalSteps - 1}
            <Button
              size="sm"
              onclick={() => (step += 1)}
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
