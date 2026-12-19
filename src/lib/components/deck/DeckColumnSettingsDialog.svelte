<script lang="ts">
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Field from "$lib/components/ui/field";
  import * as Select from "$lib/components/ui/select";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import { Button } from "$lib/components/ui/button";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Slider } from "$lib/components/ui/slider";
  import { Switch } from "$lib/components/ui/switch";
  import {
    DECK_AUTO_REFRESH_OPTIONS,
    DECK_COLUMN_ICON_OPTIONS,
    DECK_COLUMN_WIDTH_DEFAULT,
    DECK_COLUMN_WIDTH_MAX,
    DECK_COLUMN_WIDTH_MIN,
    DECK_COLUMN_WIDTH_STEP,
    REPLY_HIDE_LEVELS,
    REPOST_HIDE_LEVELS,
    clampColumnWidth,
    columnWidth,
    isDeckFeedColumn,
    type ReplyHideLevel,
    type RepostHideLevel,
  } from "$lib/domain/deckModel";
  import DeckColumnIcon from "./DeckColumnIcon.svelte";
  import { closeColumnSettings, deckSettingsUi } from "$lib/state/deckUi.svelte";
  import { deck, setColumnTitle, updateColumnSettings } from "$lib/state/deck.svelte";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { i18n, t } from "$lib/state/i18n.svelte";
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
  const isNotificationsColumn = $derived(column?.kind === "notifications");
  const isRealtimeColumn = $derived(
    column?.kind === "following" &&
      column.settings?.autoRefreshSeconds === -1,
  );
  const refreshOptions = $derived<number[]>(
    column?.kind === "following"
      ? [-1, ...DECK_AUTO_REFRESH_OPTIONS]
      : [...DECK_AUTO_REFRESH_OPTIONS],
  );
  const repostLevel = $derived<RepostHideLevel>(
    column?.settings?.hideRepost ??
      (column?.settings?.hideReposts ? "none" : "all"),
  );
  const replyLevel = $derived<ReplyHideLevel>(
    column?.settings?.hideReply ??
      (column?.settings?.hideReplies ? "me" : "all"),
  );
  const languageFilterEnabled = $derived(
    column?.settings?.languageFilterEnabled ??
      Boolean(column?.settings?.languageFilter),
  );
  const selectedLanguages = $derived(
    (column?.settings?.languageFilter ?? "")
      .split(",")
      .map((item) => item.trim().toLowerCase())
      .filter(Boolean),
  );
  const LANGUAGE_CODES = [
    "ja",
    "en",
    "zh",
    "ko",
    "es",
    "fr",
    "de",
    "pt",
    "it",
    "ru",
    "ar",
    "hi",
    "th",
    "vi",
    "id",
    "tr",
    "pl",
    "nl",
    "uk",
  ] as const;
  const languageOptions = $derived.by(() => {
    let names: Intl.DisplayNames | null = null;
    try {
      names = new Intl.DisplayNames([i18n.locale], { type: "language" });
    } catch {
      names = null;
    }
    return LANGUAGE_CODES.map((code) => ({
      code,
      label: names?.of(code) ?? code,
    }));
  });
  const repostLabels: Record<RepostHideLevel, string> = {
    all: "deck.repostAll",
    many: "deck.repostMany",
    soso: "deck.repostSoso",
    less: "deck.repostLess",
    none: "deck.repostNone",
  };
  const replyLabels: Record<ReplyHideLevel, string> = {
    all: "deck.replyAll",
    following: "deck.replyFollowing",
    me: "deck.replyMe",
  };

  const autoScrollOptions = [
    { value: 0, labelKey: "deck.autoScrollOff" },
    { value: 15, labelKey: "deck.autoScroll15" },
    { value: 30, labelKey: "deck.autoScroll30" },
    { value: 60, labelKey: "deck.autoScroll60" },
    { value: 120, labelKey: "deck.autoScroll120" },
  ];

  const refreshItems = $derived(
    refreshOptions.map((option) => ({
      value: String(option),
      label: refreshLabel(option),
    })),
  );
  const autoScrollItems = $derived(
    autoScrollOptions.map((option) => ({
      value: String(option.value),
      label: t(option.labelKey),
    })),
  );
  const repostItems = $derived(
    REPOST_HIDE_LEVELS.map((option) => ({
      value: option,
      label: t(repostLabels[option]),
    })),
  );
  const replyItems = $derived(
    REPLY_HIDE_LEVELS.map((option) => ({
      value: option,
      label: t(replyLabels[option]),
    })),
  );

  const refreshValue = $derived(
    String(
      column?.settings?.autoRefreshSeconds ??
        (column?.settings?.autoRefresh === false ? 0 : 20),
    ),
  );
  const autoScrollValue = $derived(
    String(column?.settings?.autoScrollSeconds ?? 0),
  );
  const mediaColumnsValue = $derived(
    String(column?.settings?.mediaColumns ?? 3),
  );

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

  function setWidth(width: number) {
    if (!Number.isFinite(width)) return;
    if (column) updateColumnSettings(column.id, { width: clampColumnWidth(width) });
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

  function setHideRepost(level: RepostHideLevel) {
    if (!column) return;
    updateColumnSettings(column.id, {
      hideRepost: level,
      hideReposts: undefined,
    });
  }

  function setHideReply(level: ReplyHideLevel) {
    if (!column) return;
    updateColumnSettings(column.id, {
      hideReply: level,
      hideReplies: undefined,
    });
  }

  function toggleLanguage(code: string) {
    if (!column) return;
    const current = new Set(selectedLanguages);
    if (current.has(code)) current.delete(code);
    else current.add(code);
    const ordered = LANGUAGE_CODES.filter((item) => current.has(item));
    updateColumnSettings(column.id, {
      languageFilter: ordered.length > 0 ? ordered.join(",") : undefined,
      languageFilterEnabled: true,
    });
  }

  function toggleSetting(
    key:
      | "showRepostedReply"
      | "hideQuote"
      | "languageFilterEnabled"
      | "onlyShowUnread"
      | "hideCounts"
      | "notificationPriority",
    value: boolean,
  ) {
    if (column) updateColumnSettings(column.id, { [key]: value });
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
      <div class="flex min-h-0 min-w-0 flex-1 flex-col overflow-x-hidden overflow-y-auto pr-3">
        <Field.FieldGroup class="gap-6">
          <Field.Field class="gap-2.5">
            <Field.FieldLabel for="deck-column-name">
              {t("deck.columnName")}
            </Field.FieldLabel>
            <Input
              id="deck-column-name"
              type="text"
              maxlength={60}
              value={column.title ?? ""}
              placeholder={t("deck.columnNamePlaceholder")}
              onchange={(event) =>
                setColumnTitle(column.id, event.currentTarget.value)}
            />
          </Field.Field>

          <Field.Field class="gap-2.5">
            <div class="flex items-center justify-between gap-3">
              <Field.FieldLabel>{t("deck.width")}</Field.FieldLabel>
              <span class="text-xs tabular-nums text-ink-faint">
                {columnWidth(column)}px
              </span>
            </div>
            <Slider
              type="single"
              value={columnWidth(column)}
              min={DECK_COLUMN_WIDTH_MIN}
              max={DECK_COLUMN_WIDTH_MAX}
              step={DECK_COLUMN_WIDTH_STEP}
              aria-label={t("deck.width")}
              onValueChange={(value) => setWidth(value)}
            />
            <div class="flex items-center gap-2">
              <Input
                type="number"
                min={DECK_COLUMN_WIDTH_MIN}
                max={DECK_COLUMN_WIDTH_MAX}
                step={DECK_COLUMN_WIDTH_STEP}
                value={columnWidth(column)}
                aria-label={t("deck.width")}
                onchange={(event) =>
                  setWidth(Number(event.currentTarget.value))}
                class="w-20 tabular-nums"
              />
              <span class="text-xs text-ink-faint">px</span>
              <Button
                variant="outline"
                size="sm"
                onclick={() => setWidth(DECK_COLUMN_WIDTH_DEFAULT)}
                class="ml-auto"
              >
                {t("deck.widthReset")}
              </Button>
            </div>
          </Field.Field>

          <Field.Field class="gap-2.5">
            <Field.FieldLabel>{t("deck.icon")}</Field.FieldLabel>
            <ToggleGroup.Root
              type="single"
              value={column.settings?.icon ?? ""}
              onValueChange={(value) =>
                setIcon(
                  value
                    ? (value as (typeof DECK_COLUMN_ICON_OPTIONS)[number])
                    : undefined,
                )}
              variant="outline"
              size="sm"
              spacing={4}
              class="grid w-full grid-cols-5 gap-2"
            >
              {#each DECK_COLUMN_ICON_OPTIONS as option (option)}
                <ToggleGroup.Item
                  value={option}
                  aria-label={t(`deck.icon.${option}`)}
                  title={t(`deck.icon.${option}`)}
                  class="size-9"
                >
                  <DeckColumnIcon kind={column.kind} icon={option} />
                </ToggleGroup.Item>
              {/each}
            </ToggleGroup.Root>
          </Field.Field>

          {#if isMediaColumn}
            <Field.Field class="gap-2.5">
              <Field.FieldLabel>{t("deck.mediaColumns")}</Field.FieldLabel>
              <ToggleGroup.Root
                type="single"
                value={mediaColumnsValue}
                onValueChange={(value) => {
                  const count = Number(value);
                  if (count !== 1 && count !== 2 && count !== 3) return;
                  updateColumnSettings(column.id, { mediaColumns: count });
                }}
                variant="outline"
                size="sm"
                spacing={4}
                class="w-full gap-1.5"
              >
                {#each [1, 2, 3] as count (count)}
                  <ToggleGroup.Item value={String(count)} class="flex-1">
                    {count}
                  </ToggleGroup.Item>
                {/each}
              </ToggleGroup.Root>
            </Field.Field>
          {/if}

          {#if isFeed}
            <Field.Field class="gap-2.5">
              <div class="flex items-center justify-between gap-3">
                <Field.FieldLabel for="deck-auto-refresh">
                  {t("deck.autoRefresh")}
                </Field.FieldLabel>
                <Select.Root
                  type="single"
                  value={refreshValue}
                  items={refreshItems}
                  onValueChange={(value) => setRefreshSeconds(Number(value))}
                >
                  <Select.Trigger
                    id="deck-auto-refresh"
                    class="min-w-32"
                    aria-label={t("deck.autoRefresh")}
                  >
                    <Select.Value />
                  </Select.Trigger>
                  <Select.Content>
                    <Select.Group>
                      {#each refreshOptions as option (option)}
                        <Select.Item
                          value={String(option)}
                          label={refreshLabel(option)}
                        >
                          {refreshLabel(option)}
                        </Select.Item>
                      {/each}
                    </Select.Group>
                  </Select.Content>
                </Select.Root>
              </div>
            </Field.Field>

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
                    class="flex-1"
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
                    class="flex-1"
                  >
                    {t("realtime.manageListeners")}
                  </Button>
                </div>
              </div>
            {/if}

            <Field.Field orientation="horizontal" class="items-center justify-between gap-3">
              <Field.FieldLabel for="deck-auto-scroll">
                {t("deck.autoScroll")}
              </Field.FieldLabel>
              <Select.Root
                type="single"
                value={autoScrollValue}
                items={autoScrollItems}
                onValueChange={(value) => setAutoScroll(Number(value))}
              >
                <Select.Trigger
                  id="deck-auto-scroll"
                  class="min-w-32"
                  aria-label={t("deck.autoScroll")}
                >
                  <Select.Value />
                </Select.Trigger>
                <Select.Content>
                  <Select.Group>
                    {#each autoScrollOptions as option (option.value)}
                      <Select.Item
                        value={String(option.value)}
                        label={t(option.labelKey)}
                      >
                        {t(option.labelKey)}
                      </Select.Item>
                    {/each}
                  </Select.Group>
                </Select.Content>
              </Select.Root>
            </Field.Field>

            <Field.FieldSet>
              <Field.Legend variant="label">
                {t("deck.repostFrequency")}
              </Field.Legend>
              <Field.Field orientation="horizontal" class="items-center justify-between gap-3">
                <Field.FieldLabel for="deck-hide-repost">
                  {t("deck.hideReposts")}
                </Field.FieldLabel>
                <Select.Root
                  type="single"
                  value={repostLevel}
                  items={repostItems}
                  onValueChange={(value) =>
                    setHideRepost(value as RepostHideLevel)}
                >
                  <Select.Trigger
                    id="deck-hide-repost"
                    class="min-w-36"
                    aria-label={t("deck.hideReposts")}
                  >
                    <Select.Value />
                  </Select.Trigger>
                  <Select.Content>
                    <Select.Group>
                      {#each REPOST_HIDE_LEVELS as option (option)}
                        <Select.Item value={option} label={t(repostLabels[option])}>
                          {t(repostLabels[option])}
                        </Select.Item>
                      {/each}
                    </Select.Group>
                  </Select.Content>
                </Select.Root>
              </Field.Field>
              <Field.Field orientation="horizontal" class="items-center justify-between gap-3">
                <Field.FieldLabel for="deck-hide-reply">
                  {t("deck.hideReplies")}
                </Field.FieldLabel>
                <Select.Root
                  type="single"
                  value={replyLevel}
                  items={replyItems}
                  onValueChange={(value) =>
                    setHideReply(value as ReplyHideLevel)}
                >
                  <Select.Trigger
                    id="deck-hide-reply"
                    class="min-w-36"
                    aria-label={t("deck.hideReplies")}
                  >
                    <Select.Value />
                  </Select.Trigger>
                  <Select.Content>
                    <Select.Group>
                      {#each REPLY_HIDE_LEVELS as option (option)}
                        <Select.Item value={option} label={t(replyLabels[option])}>
                          {t(replyLabels[option])}
                        </Select.Item>
                      {/each}
                    </Select.Group>
                  </Select.Content>
                </Select.Root>
              </Field.Field>
            </Field.FieldSet>

            <Field.Field orientation="horizontal" class="items-center justify-between gap-3">
              <Field.FieldLabel for="deck-show-reposted-reply">
                {t("deck.showRepostedReply")}
              </Field.FieldLabel>
              <Switch
                id="deck-show-reposted-reply"
                checked={Boolean(column.settings?.showRepostedReply)}
                onCheckedChange={(checked) =>
                  toggleSetting("showRepostedReply", checked)}
                aria-label={t("deck.showRepostedReply")}
              />
            </Field.Field>

            <Field.Field orientation="horizontal" class="items-center justify-between gap-3">
              <Field.FieldLabel for="deck-hide-quote">
                {t("deck.hideQuotes")}
              </Field.FieldLabel>
              <Switch
                id="deck-hide-quote"
                checked={Boolean(column.settings?.hideQuote)}
                onCheckedChange={(checked) =>
                  toggleSetting("hideQuote", checked)}
                aria-label={t("deck.hideQuotes")}
              />
            </Field.Field>

            <Field.Field orientation="horizontal" class="items-center justify-between gap-3">
              <Field.FieldLabel for="deck-language-filter">
                {t("deck.languageFilterEnable")}
              </Field.FieldLabel>
              <Switch
                id="deck-language-filter"
                checked={languageFilterEnabled}
                onCheckedChange={(checked) =>
                  toggleSetting("languageFilterEnabled", checked)}
                aria-label={t("deck.languageFilterEnable")}
              />
            </Field.Field>

            {#if languageFilterEnabled}
              <Field.FieldSet>
                <Field.Description>
                  {t("deck.languageFilterHint")}
                </Field.Description>
                <div class="grid max-h-40 grid-cols-2 gap-1 overflow-y-auto pr-1">
                  {#each languageOptions as option (option.code)}
                    {@const checked = selectedLanguages.includes(option.code)}
                    {@const id = `deck-language-${option.code}`}
                    <div class="flex min-w-0 items-center gap-2">
                      <Checkbox
                        {id}
                        {checked}
                        onCheckedChange={() => toggleLanguage(option.code)}
                        aria-label={option.label}
                      />
                      <Label for={id} class="min-w-0 flex-1 truncate font-normal">
                        {option.label}
                      </Label>
                    </div>
                  {/each}
                </div>
              </Field.FieldSet>
            {/if}
          {/if}

          {#if isNotificationsColumn}
            <Field.FieldSet>
              <Field.Legend variant="label">
                {t("deck.notificationSettings")}
              </Field.Legend>
              <Field.Field orientation="horizontal" class="items-center justify-between gap-3">
                <Field.FieldLabel for="deck-only-unread">
                  {t("deck.onlyShowUnread")}
                </Field.FieldLabel>
                <Switch
                  id="deck-only-unread"
                  checked={Boolean(column.settings?.onlyShowUnread)}
                  onCheckedChange={(checked) =>
                    toggleSetting("onlyShowUnread", checked)}
                  aria-label={t("deck.onlyShowUnread")}
                />
              </Field.Field>
              <Field.Field orientation="horizontal" class="items-center justify-between gap-3">
                <Field.FieldLabel for="deck-hide-counts">
                  {t("deck.hideNotificationCounts")}
                </Field.FieldLabel>
                <Switch
                  id="deck-hide-counts"
                  checked={Boolean(column.settings?.hideCounts)}
                  onCheckedChange={(checked) =>
                    toggleSetting("hideCounts", checked)}
                  aria-label={t("deck.hideNotificationCounts")}
                />
              </Field.Field>
              <Field.Field orientation="horizontal" class="items-center justify-between gap-3">
                <Field.FieldLabel for="deck-notification-priority">
                  {t("deck.notificationPriority")}
                </Field.FieldLabel>
                <Switch
                  id="deck-notification-priority"
                  checked={Boolean(column.settings?.notificationPriority)}
                  onCheckedChange={(checked) =>
                    toggleSetting("notificationPriority", checked)}
                  aria-label={t("deck.notificationPriority")}
                />
              </Field.Field>
            </Field.FieldSet>
          {/if}
        </Field.FieldGroup>
      </div>
    {/if}
  </Dialog.Content>
</Dialog.Root>
