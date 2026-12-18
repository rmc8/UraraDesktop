<script lang="ts">
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import {
    DECK_AUTO_REFRESH_OPTIONS,
    DECK_COLUMN_ICON_OPTIONS,
    columnWidth,
    isDeckFeedColumn,
    type DeckColumnWidth,
  } from "$lib/domain/deckModel";
  import DeckColumnIcon from "./DeckColumnIcon.svelte";
  import { closeColumnSettings, deckSettingsUi } from "$lib/state/deckUi.svelte";
  import { deck, setColumnTitle, updateColumnSettings } from "$lib/state/deck.svelte";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { t } from "$lib/state/i18n.svelte";
  import {
    openTimelineStreamDialog,
    refreshRealtimeFollows,
    timelineStreamState,
  } from "$lib/state/timelineStream.svelte";

  const column = $derived(
    deck.columns.find((item) => item.id === deckSettingsUi.columnId) ?? null,
  );
  const isFeed = $derived(column ? isDeckFeedColumn(column) : false);
  const isMediaColumn = $derived(
    column?.kind === "media" || column?.kind === "author-media",
  );
  const isRealtimeColumn = $derived(
    column?.kind === "following" &&
      column.settings?.autoRefreshSeconds === -1,
  );
  const refreshOptions = $derived<number[]>(
    column?.kind === "following"
      ? [-1, ...DECK_AUTO_REFRESH_OPTIONS]
      : [...DECK_AUTO_REFRESH_OPTIONS],
  );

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

  function refreshLabel(seconds: number): string {
    switch (seconds) {
      case -1:
        return t("deck.refreshRealtime");
      case 0:
        return t("deck.refreshOff");
      case 10:
        return t("deck.refresh10");
      case 20:
        return t("deck.refresh20");
      case 30:
        return t("deck.refresh30");
      case 60:
        return t("deck.refresh60");
      case 300:
        return t("deck.refresh300");
      case 600:
        return t("deck.refresh600");
      default:
        return t("deck.refresh1800");
    }
  }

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

  function setRefreshSeconds(seconds: number) {
    if (!column) return;
    updateColumnSettings(column.id, {
      autoRefreshSeconds: seconds,
      autoRefresh: seconds === 0 ? false : undefined,
    });
  }

  function toggle(key: "hideReplies" | "hideReposts") {
    if (!column) return;
    if (key === "hideReplies") {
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
            {t("deck.columnName")}
          </span>
          <input
            type="text"
            maxlength="60"
            value={column.title ?? ""}
            placeholder={t("deck.columnNamePlaceholder")}
            aria-label={t("deck.columnName")}
            onchange={(event) =>
              setColumnTitle(column.id, event.currentTarget.value)}
            class="h-8 w-full rounded-md border border-line bg-panel px-2 text-xs text-ink outline-none placeholder:text-ink-faint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
          />
        </div>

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

        {#if isMediaColumn}
          <div class="flex flex-col gap-2">
            <span class="text-xs font-medium text-ink-muted">
              {t("deck.mediaColumns")}
            </span>
            <div class="flex gap-1.5">
              {#each [1, 2, 3] as count (count)}
                {@const active = (column.settings?.mediaColumns ?? 3) === count}
                <Button
                  variant={active ? "default" : "outline"}
                  size="sm"
                  aria-pressed={active}
                  onclick={() =>
                    updateColumnSettings(column.id, {
                      mediaColumns: count as 1 | 2 | 3,
                    })}
                  class="h-8 flex-1 rounded-lg px-2 text-xs font-medium"
                >
                  {count}
                </Button>
              {/each}
            </div>
          </div>
        {/if}

        {#if isFeed}
          <div class="flex flex-col gap-2">
            <label class="flex items-center justify-between gap-3 text-xs text-ink-muted">
              <span>{t("deck.autoRefresh")}</span>
              <select
                value={String(
                  column.settings?.autoRefreshSeconds ??
                    (column.settings?.autoRefresh === false ? 0 : 20),
                )}
                aria-label={t("deck.autoRefresh")}
                onchange={(event) =>
                  setRefreshSeconds(Number(event.currentTarget.value))}
                class="h-8 cursor-pointer rounded-md border border-line bg-panel px-2 text-xs text-ink outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
              >
                {#each refreshOptions as option (option)}
                  <option value={String(option)}>
                    {refreshLabel(option)}
                  </option>
                {/each}
              </select>
            </label>
            {#if isRealtimeColumn}
              <div
                class="flex flex-col gap-2 rounded-lg border border-line px-3 py-2 text-xs text-ink-muted"
              >
                <p class="leading-relaxed">{t("deck.realtimeNotice")}</p>
                <span class="tabular-nums text-ink-faint">
                  {t("realtime.followsCount", {
                    count: timelineStreamState.followCount,
                  })}
                </span>
                <div class="flex gap-1.5">
                  <Button
                    variant="outline"
                    size="sm"
                    onclick={() => void refreshRealtimeFollows()}
                    class="h-8 flex-1 rounded-lg px-2 text-xs font-medium"
                  >
                    {t("realtime.refreshFollows")}
                  </Button>
                  <Button
                    variant="outline"
                    size="sm"
                    onclick={() => {
                      closeColumnSettings();
                      openTimelineStreamDialog();
                    }}
                    class="h-8 flex-1 rounded-lg px-2 text-xs font-medium"
                  >
                    {t("realtime.manageListeners")}
                  </Button>
                </div>
              </div>
            {/if}
            <label class="flex flex-col gap-1 text-xs text-ink-muted">
              <span>{t("deck.languageFilter")}</span>
              <input
                type="text"
                maxlength="80"
                value={column.settings?.languageFilter ?? ""}
                placeholder={t("deck.languageFilterPlaceholder")}
                aria-label={t("deck.languageFilter")}
                onchange={(event) =>
                  updateColumnSettings(column.id, {
                    languageFilter:
                      event.currentTarget.value.trim() || undefined,
                  })}
                class="h-8 w-full rounded-md border border-line bg-panel px-2 text-xs text-ink outline-none placeholder:text-ink-faint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
              />
            </label>
          </div>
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
          </div>
        {/if}
      </div>
    {/if}
  </Dialog.Content>
</Dialog.Root>
