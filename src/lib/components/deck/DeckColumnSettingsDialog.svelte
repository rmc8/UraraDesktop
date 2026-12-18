<script lang="ts">
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import {
    DECK_COLUMN_ICON_OPTIONS,
    columnWidth,
    isDeckFeedColumn,
    type DeckColumnWidth,
  } from "$lib/domain/deckModel";
  import DeckColumnIcon from "./DeckColumnIcon.svelte";
import { closeColumnSettings, deckSettingsUi } from "$lib/state/deckUi.svelte";
import { deck, updateColumnSettings } from "$lib/state/deck.svelte";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { t } from "$lib/state/i18n.svelte";

  const column = $derived(
    deck.columns.find((item) => item.id === deckSettingsUi.columnId) ?? null,
  );
  const isFeed = $derived(column ? isDeckFeedColumn(column) : false);

  const widthOptions: { value: DeckColumnWidth; labelKey: string }[] = [
    { value: "narrow", labelKey: "deck.widthNarrow" },
    { value: "normal", labelKey: "deck.widthNormal" },
    { value: "wide", labelKey: "deck.widthWide" },
  ];

  const autoScrollOptions = [
    { value: 0, labelKey: "deck.autoScrollOff" },
    { value: 15, labelKey: "deck.autoScroll15" },
    { value: 30, labelKey: "deck.autoScroll30" },
    { value: 60, labelKey: "deck.autoScroll60" },
    { value: 120, labelKey: "deck.autoScroll120" },
  ];

  function setWidth(width: DeckColumnWidth) {
    if (column) updateColumnSettings(column.id, { width });
  }

  function setIcon(icon: (typeof DECK_COLUMN_ICON_OPTIONS)[number] | undefined) {
    if (column) updateColumnSettings(column.id, { icon });
  }

  function setAutoScroll(seconds: number) {
    if (!column) return;
    updateColumnSettings(column.id, {
      autoScrollSeconds: seconds > 0 ? seconds : undefined,
    });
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
  <Dialog.Content class={settingsDialogClass("small")}>
    <Dialog.Header>
      <Dialog.Title>{t("deck.settingsTitle")}</Dialog.Title>
    </Dialog.Header>

    {#if column}
      <div
        class="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto"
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

        <div class="flex flex-col gap-2">
          <span class="text-xs font-medium text-ink-muted">
            {t("deck.icon")}
          </span>
          <div class="grid grid-cols-5 gap-1.5">
            {#each DECK_COLUMN_ICON_OPTIONS as option (option)}
              {@const active = column.settings?.icon === option}
              <Button
                variant={active ? "default" : "outline"}
                size="icon-sm"
                aria-pressed={active}
                aria-label={t(`deck.icon.${option}`)}
                title={t(`deck.icon.${option}`)}
                onclick={() => setIcon(active ? undefined : option)}
                class="size-9 rounded-lg"
              >
                <DeckColumnIcon kind={column.kind} icon={option} />
              </Button>
            {/each}
          </div>
        </div>

        {#if isFeed}
          <div class="flex flex-col gap-2">
            <label class="flex items-center justify-between gap-3 text-xs text-ink-muted">
              <span>{t("deck.autoScroll")}</span>
              <select
                value={String(column.settings?.autoScrollSeconds ?? 0)}
                aria-label={t("deck.autoScroll")}
                onchange={(event) =>
                  setAutoScroll(Number(event.currentTarget.value))}
                class="h-8 cursor-pointer rounded-md border border-line bg-panel px-2 text-xs text-ink outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
              >
                {#each autoScrollOptions as option (option.value)}
                  <option value={String(option.value)}>
                    {t(option.labelKey)}
                  </option>
                {/each}
              </select>
            </label>
          </div>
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
