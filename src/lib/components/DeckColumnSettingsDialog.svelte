<script lang="ts">
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import {
    closeColumnSettings,
    columnWidth,
    deck,
    deckSettingsUi,
    isDeckFeedColumn,
    updateColumnSettings,
    type DeckColumnWidth,
  } from "$lib/deck.svelte";
  import { SETTINGS_DIALOG_CLASS } from "$lib/dialogSize";
  import { t } from "$lib/i18n.svelte";

  const column = $derived(
    deck.columns.find((item) => item.id === deckSettingsUi.columnId) ?? null,
  );
  const isFeed = $derived(column ? isDeckFeedColumn(column) : false);

  const widthOptions: { value: DeckColumnWidth; labelKey: string }[] = [
    { value: "narrow", labelKey: "deck.widthNarrow" },
    { value: "normal", labelKey: "deck.widthNormal" },
    { value: "wide", labelKey: "deck.widthWide" },
  ];

  function setWidth(width: DeckColumnWidth) {
    if (column) updateColumnSettings(column.id, { width });
  }

  function toggle(key: "hideReplies" | "hideReposts" | "autoRefresh") {
    if (!column) return;
    if (key === "autoRefresh") {
      updateColumnSettings(column.id, {
        autoRefresh: column.settings?.autoRefresh === false,
      });
    } else if (key === "hideReplies") {
      updateColumnSettings(column.id, {
        hideReplies: !column.settings?.hideReplies,
      });
    } else {
      updateColumnSettings(column.id, {
        hideReposts: !column.settings?.hideReposts,
      });
    }
  }
</script>

<Dialog.Root
  open={column !== null}
  onOpenChange={(open) => {
    if (!open) closeColumnSettings();
  }}
>
  <Dialog.Content class={SETTINGS_DIALOG_CLASS}>
    <Dialog.Header>
      <Dialog.Title>{t("deck.settingsTitle")}</Dialog.Title>
    </Dialog.Header>

    {#if column}
      <div
        class={isFeed
          ? "grid min-h-0 flex-1 content-start gap-6 overflow-y-auto md:grid-cols-2"
          : "flex min-h-0 max-w-xl flex-1 flex-col gap-5 overflow-y-auto"}
      >
        <div class="flex flex-col gap-2">
          <span class="text-xs font-medium text-ink-muted">
            {t("deck.width")}
          </span>
          <div class="flex gap-1.5">
            {#each widthOptions as option (option.value)}
              {@const active = (column.settings?.width ?? "normal") === option.value}
              <Button
                variant={active ? "default" : "outline"}
                size="sm"
                aria-pressed={active}
                onclick={() => setWidth(option.value)}
                class="h-8 flex-1 rounded-lg px-2 text-xs font-medium"
              >
                {t(option.labelKey)}
              </Button>
            {/each}
          </div>
          <span class="text-xs tabular-nums text-ink-faint">
            {columnWidth(column)}px
          </span>
        </div>

        {#if isFeed}
          <div class="flex flex-col gap-2">
            <label
              class="flex cursor-pointer items-center justify-between gap-3 rounded-lg border border-line px-3 py-2 text-sm text-ink"
            >
              <span>{t("deck.hideReplies")}</span>
              <input
                type="checkbox"
                checked={Boolean(column.settings?.hideReplies)}
                onchange={() => toggle("hideReplies")}
                class="size-4 accent-brand"
              />
            </label>
            <label
              class="flex cursor-pointer items-center justify-between gap-3 rounded-lg border border-line px-3 py-2 text-sm text-ink"
            >
              <span>{t("deck.hideReposts")}</span>
              <input
                type="checkbox"
                checked={Boolean(column.settings?.hideReposts)}
                onchange={() => toggle("hideReposts")}
                class="size-4 accent-brand"
              />
            </label>
            <label
              class="flex cursor-pointer items-center justify-between gap-3 rounded-lg border border-line px-3 py-2 text-sm text-ink"
            >
              <span>{t("deck.autoRefresh")}</span>
              <input
                type="checkbox"
                checked={column.settings?.autoRefresh !== false}
                onchange={() => toggle("autoRefresh")}
                class="size-4 accent-brand"
              />
            </label>
          </div>
        {/if}
      </div>
    {/if}
  </Dialog.Content>
</Dialog.Root>
