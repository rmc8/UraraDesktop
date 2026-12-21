<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { Spinner } from "$lib/components/ui/spinner";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import Columns3 from "@lucide/svelte/icons/columns-3";
  import LayoutGrid from "@lucide/svelte/icons/layout-grid";
  import SearchIcon from "@lucide/svelte/icons/search";
  import ModerationSettingsPanel from "./ModerationSettingsPanel.svelte";
  import ThemeSettingsPanel from "./ThemeSettingsPanel.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
  import * as Select from "$lib/components/ui/select";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import { Switch } from "$lib/components/ui/switch";
  import { Input } from "$lib/components/ui/input";
  import { copyToClipboard } from "$lib/domain/clipboard";
  import { exportRepoCar } from "$lib/api/settings";
  import { toAppError } from "$lib/domain/errors";
  import {
    KEYBINDING_ITEMS,
    chordFromKeyboardEvent,
    keysForBinding,
  } from "$lib/domain/keybindings";
  import {
    applySettingsBackup,
    parseSettingsBackup,
    serializeSettingsBackup,
  } from "$lib/domain/settingsBackup";
  import {
    bindingFor,
    keybindingsState,
    resetAllKeybindings,
    resetKeybinding,
    setKeybinding,
  } from "$lib/state/keybindings.svelte";
  import {
    LANGUAGE_OPTIONS,
    REPLY_RESTRICTIONS,
    type ReplyRestriction,
  } from "$lib/domain/composeModel";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import {
    CONTENT_LABELS,
    CONTENT_VISIBILITIES,
    INTEREST_TAGS,
    NOTIFICATION_PREF_NAMES,
    THREAD_SORTS,
    labelVisibility,
    type AllowIncoming,
    type ChatNotificationPrefName,
    type CreatedAppPassword,
    type FeedViewSettings,
  } from "$lib/domain/settingsModel";
  import { formatRelativeTime } from "$lib/domain/time";
  import { cn } from "$lib/domain/utils";
  import { auth } from "$lib/state/auth.svelte";
  import { deckDisplay, setDeckDisplayMode } from "$lib/state/deck.svelte";
  import {
    desktopNotifications,
    sendTestDesktopNotification,
    setDesktopNotificationsEnabled,
  } from "$lib/state/desktopNotifications.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { loadModerationLists } from "$lib/state/moderation.svelte";
  import { openSupportDialog } from "$lib/state/support.svelte";
  import { clearFeedCache } from "$lib/state/timeline.svelte";
  import {
    addLocalMutedKeyword,
    addLocalMutedRegex,
    addRepostMutedActor,
    localPrefs,
    removeLocalMutedKeyword,
    removeLocalMutedRegex,
    removeRepostMutedActor,
    setLocalPref,
    toggleContentLanguage,
  } from "$lib/state/localPrefs.svelte";
  import {
    addMutedWord,
    createAppPassword,
    loadSettings,
    removeMutedWord,
    revokeAppPassword,
    saveInterests,
    setAdultContentEnabled,
    setChatSettings,
    setContentLabelVisibility,
    setEmailAuthFactor,
    setHideVerificationBadges,
    setPostInteractionReplyRestriction,
    setThreadSort,
    settingsState,
    settingsUi,
    updateChatNotificationPref,
    updateFeedViewPref,
    updateNotificationPref,
    type SettingsTab,
  } from "$lib/state/settings.svelte";

  const tabs: { id: SettingsTab; labelKey: string }[] = [
    { id: "notifications", labelKey: "settings.tabs.notifications" },
    { id: "chat", labelKey: "settings.tabs.chat" },
    { id: "post", labelKey: "settings.tabs.post" },
    { id: "appearance", labelKey: "settings.tabs.appearance" },
    { id: "display", labelKey: "settings.tabs.display" },
    { id: "content", labelKey: "settings.tabs.content" },
    { id: "moderation", labelKey: "settings.tabs.moderation" },
    { id: "muted", labelKey: "settings.tabs.muted" },
    { id: "shortcuts", labelKey: "settings.tabs.shortcuts" },
    { id: "account", labelKey: "settings.tabs.account" },
  ];

  const allowOptions: { id: AllowIncoming; labelKey: string }[] = [
    { id: "all", labelKey: "settings.chat.everyone" },
    { id: "following", labelKey: "settings.chat.following" },
    { id: "none", labelKey: "settings.chat.none" },
  ];

  const chatNotificationRows: {
    key: ChatNotificationPrefName;
    labelKey: string;
  }[] = [
    { key: "chat", labelKey: "settings.chat.chatNotifications" },
    { key: "chatRequest", labelKey: "settings.chat.requestNotifications" },
  ];

  const chatNotificationIncludes: {
    id: "all" | "follows";
    labelKey: string;
  }[] = [
    { id: "all", labelKey: "settings.chat.everyone" },
    { id: "follows", labelKey: "settings.chat.following" },
  ];

  const feedDisplayRows: {
    key: keyof FeedViewSettings;
    labelKey: string;
  }[] = [
    { key: "hideReplies", labelKey: "settings.display.hideReplies" },
    {
      key: "hideRepliesByUnfollowed",
      labelKey: "settings.display.hideRepliesByUnfollowed",
    },
    { key: "hideReposts", labelKey: "settings.display.hideReposts" },
    { key: "hideQuotePosts", labelKey: "settings.display.hideQuotes" },
  ];

  let mutedDraft = $state("");
  let localKeywordDraft = $state("");
  let regexDraft = $state("");
  let regexError = $state(false);
  let repostActorDraft = $state("");
  let appPasswordName = $state("");

  const localToggleRows: {
    key:
      | "requireAltText"
      | "autoplayVideos"
      | "reduceMotion"
      | "hideReactionCounts"
      | "hideHorizontalScrollbars"
      | "zenMode"
      | "showQuickFilterBar"
      | "autoTranslate";
    labelKey: string;
  }[] = [
    { key: "requireAltText", labelKey: "settings.local.requireAltText" },
    { key: "autoplayVideos", labelKey: "settings.local.autoplayVideos" },
    { key: "reduceMotion", labelKey: "settings.local.reduceMotion" },
    {
      key: "hideReactionCounts",
      labelKey: "settings.local.hideReactionCounts",
    },
    {
      key: "hideHorizontalScrollbars",
      labelKey: "settings.local.hideHorizontalScrollbars",
    },
    { key: "zenMode", labelKey: "settings.local.zenMode" },
    {
      key: "showQuickFilterBar",
      labelKey: "settings.local.quickFilterBar",
    },
    { key: "autoTranslate", labelKey: "settings.local.autoTranslate" },
  ];
  const notificationIncludeItems = $derived([
    { value: "all", label: t("settings.fromEveryone") },
    { value: "follows", label: t("settings.fromFollows") },
  ]);
  const threadSortItems = $derived(
    THREAD_SORTS.map((sort) => ({
      value: sort,
      label: t(`settings.display.sort.${sort}`),
    })),
  );
  const contentVisibilityItems = $derived(
    CONTENT_VISIBILITIES.map((visibility) => ({
      value: visibility,
      label: t(`settings.visibility.${visibility}`),
    })),
  );
  const translationLanguageItems = $derived(
    LANGUAGE_OPTIONS.filter((option) => option.id).map((option) => ({
      value: option.id,
      label: t(option.labelKey),
    })),
  );
  const imageLayoutItems = $derived([
    { value: "grid", label: t("settings.local.imageLayoutGrid") },
    { value: "horizontal", label: t("settings.local.imageLayoutHorizontal") },
  ]);
  const defaultPostLanguageItems = $derived(
    LANGUAGE_OPTIONS.map((option) => ({
      value: option.id || "auto",
      label: t(option.labelKey),
    })),
  );
  let createdPassword = $state<CreatedAppPassword | null>(null);
  let copied = $state(false);
  let cacheCleared = $state(false);
  let exportingRepo = $state(false);
  let exportError = $state<string | null>(null);
  let backupError = $state<string | null>(null);
  let importInput = $state<HTMLInputElement | null>(null);
  let settingsQuery = $state("");
  let recordingId = $state<string | null>(null);
  let recordedChords = $state<string[]>([]);

  const settingsSearchEntries: { tab: SettingsTab; labelKey: string }[] = [
    ...tabs.map((tab) => ({ tab: tab.id, labelKey: tab.labelKey })),
    { tab: "appearance", labelKey: "sidebar.language" },
    { tab: "notifications", labelKey: "settings.desktop.enable" },
    { tab: "notifications", labelKey: "settings.notifications.types" },
    { tab: "notifications", labelKey: "settings.notificationType.like" },
    { tab: "notifications", labelKey: "settings.notificationType.likeViaRepost" },
    { tab: "notifications", labelKey: "settings.notificationType.reply" },
    { tab: "notifications", labelKey: "settings.notificationType.repost" },
    { tab: "notifications", labelKey: "settings.notificationType.repostViaRepost" },
    { tab: "notifications", labelKey: "settings.notificationType.mention" },
    { tab: "notifications", labelKey: "settings.notificationType.quote" },
    { tab: "notifications", labelKey: "settings.notificationType.follow" },
    { tab: "notifications", labelKey: "settings.notificationType.starterpackJoined" },
    { tab: "notifications", labelKey: "settings.notificationType.subscribedPost" },
    { tab: "notifications", labelKey: "settings.notificationType.verified" },
    { tab: "notifications", labelKey: "settings.notificationType.unverified" },
    { tab: "chat", labelKey: "settings.chat.allowIncoming" },
    { tab: "chat", labelKey: "settings.chat.allowGroupInvites" },
    { tab: "chat", labelKey: "settings.chat.chatNotifications" },
    { tab: "chat", labelKey: "settings.chat.requestNotifications" },
    { tab: "post", labelKey: "settings.post.defaultReply" },
    { tab: "display", labelKey: "settings.display.hideReplies" },
    { tab: "display", labelKey: "settings.display.hideReposts" },
    { tab: "display", labelKey: "settings.display.hideQuotes" },
    { tab: "display", labelKey: "settings.display.threadSort" },
    { tab: "display", labelKey: "layout.deckDisplay" },
    { tab: "display", labelKey: "layout.deckColumns" },
    { tab: "display", labelKey: "layout.deckTiles" },
    { tab: "display", labelKey: "settings.local.openInDeckDirectly" },
    { tab: "content", labelKey: "settings.content.adult" },
    { tab: "content", labelKey: "settings.content.labels" },
    { tab: "content", labelKey: "settings.verification.hideBadges" },
    { tab: "content", labelKey: "settings.interests.title" },
    { tab: "content", labelKey: "settings.local.requireAltText" },
    { tab: "content", labelKey: "settings.local.autoplayVideos" },
    { tab: "content", labelKey: "settings.local.reduceMotion" },
    { tab: "content", labelKey: "settings.local.hideReactionCounts" },
    { tab: "content", labelKey: "settings.local.hideHorizontalScrollbars" },
    { tab: "content", labelKey: "settings.local.zenMode" },
    { tab: "content", labelKey: "settings.local.quickFilterBar" },
    { tab: "content", labelKey: "settings.local.autoTranslate" },
    { tab: "content", labelKey: "settings.local.translationLanguage" },
    { tab: "content", labelKey: "settings.local.defaultPostLanguage" },
    { tab: "content", labelKey: "settings.local.contentLanguages" },
    { tab: "content", labelKey: "settings.local.imageLayout" },
    { tab: "moderation", labelKey: "moderation.labelersTitle" },
    { tab: "moderation", labelKey: "moderation.modlistsTitle" },
    { tab: "moderation", labelKey: "moderation.muted" },
    { tab: "moderation", labelKey: "moderation.blocked" },
    { tab: "muted", labelKey: "settings.muted.description" },
    { tab: "muted", labelKey: "settings.local.keywordMutes" },
    { tab: "muted", labelKey: "settings.local.regexMutes" },
    { tab: "muted", labelKey: "settings.local.repostMutes" },
    { tab: "shortcuts", labelKey: "settings.shortcuts.heading" },
    { tab: "account", labelKey: "settings.account.email" },
    { tab: "account", labelKey: "settings.account.email2fa" },
    { tab: "account", labelKey: "settings.account.appPasswords" },
    { tab: "account", labelKey: "settings.account.exportRepo" },
    { tab: "account", labelKey: "settings.account.clearCache" },
    { tab: "account", labelKey: "settings.account.backupTitle" },
    { tab: "account", labelKey: "settings.account.exportSettings" },
    { tab: "account", labelKey: "settings.account.importSettings" },
  ];

  const settingsSearchResults = $derived.by(() => {
    const query = settingsQuery.trim().toLocaleLowerCase();
    if (!query) return [];
    const seen = new Set<string>();
    const results: { tab: SettingsTab; labelKey: string; tabKey: string }[] =
      [];
    for (const entry of settingsSearchEntries) {
      const text = t(entry.labelKey).toLocaleLowerCase();
      if (!text.includes(query)) continue;
      const key = `${entry.tab}:${entry.labelKey}`;
      if (seen.has(key)) continue;
      seen.add(key);
      const tab = tabs.find((item) => item.id === entry.tab);
      results.push({
        tab: entry.tab,
        labelKey: entry.labelKey,
        tabKey: tab?.labelKey ?? "",
      });
      if (results.length >= 30) break;
    }
    return results;
  });
  let recordTimer: ReturnType<typeof setTimeout> | undefined;
  let keybindingError = $state<string | null>(null);

  onDestroy(() => clearTimeout(recordTimer));

  function toggleInterest(tag: string): void {
    const current = settingsState.interests?.tags ?? [];
    const next = current.includes(tag)
      ? current.filter((item) => item !== tag)
      : [...current, tag];
    void saveInterests(next);
  }

  function formatRecordedBinding(): string {
    return recordedChords.join(" ");
  }

  function beginRecording(id: string) {
    clearTimeout(recordTimer);
    recordingId = id;
    recordedChords = [];
    keybindingError = null;
  }

  function cancelRecording() {
    clearTimeout(recordTimer);
    recordingId = null;
    recordedChords = [];
  }

  function finishRecording() {
    clearTimeout(recordTimer);
    const id = recordingId;
    const binding = formatRecordedBinding();
    if (!id || !binding) {
      cancelRecording();
      return;
    }
    const result = setKeybinding(id as Parameters<typeof setKeybinding>[0], binding);
    if (!result.ok) {
      keybindingError = t(
        result.reason === "conflict"
          ? "settings.shortcuts.conflict"
          : "settings.shortcuts.invalid",
      );
      cancelRecording();
      return;
    }
    keybindingError = null;
    cancelRecording();
  }

  function handleRecordKeydown(event: KeyboardEvent) {
    if (!recordingId) return;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      cancelRecording();
      return;
    }
    if (event.key === "Enter" && recordedChords.length > 0) {
      event.preventDefault();
      event.stopPropagation();
      finishRecording();
      return;
    }
    const chord = chordFromKeyboardEvent(event);
    if (!chord) return;
    event.preventDefault();
    event.stopPropagation();
    if (recordedChords.length >= 2) return;
    recordedChords = [...recordedChords, chord];
    clearTimeout(recordTimer);
    recordTimer = setTimeout(finishRecording, 900);
  }

  function exportSettingsFile() {
    backupError = null;
    try {
      const blob = new Blob([serializeSettingsBackup(localStorage)], {
        type: "application/json",
      });
      const url = URL.createObjectURL(blob);
      const link = document.createElement("a");
      link.href = url;
      link.download = "urara-settings.json";
      link.click();
      URL.revokeObjectURL(url);
    } catch (error) {
      backupError = t("settings.account.backupError", {
        detail: toAppError(error, "settings").detail ?? "",
      });
    }
  }

  async function importSettingsFile(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    backupError = null;
    try {
      const backup = parseSettingsBackup(await file.text());
      if (!backup) {
        backupError = t("settings.account.importInvalid");
        return;
      }
      applySettingsBackup(backup, localStorage);
      window.location.reload();
    } catch (error) {
      backupError = t("settings.account.backupError", {
        detail: toAppError(error, "settings").detail ?? "",
      });
    }
  }

  $effect(() => {
    if (settingsUi.open && auth.status === "ready") {
      void loadSettings();
    }
  });

  $effect(() => {
    if (settingsUi.open && settingsUi.tab === "moderation" && auth.status === "ready") {
      untrack(() => void loadModerationLists());
    }
  });

  function handleTabKeydown(event: KeyboardEvent) {
    if (event.key !== "ArrowRight" && event.key !== "ArrowLeft" && event.key !== "Home" && event.key !== "End") {
      return;
    }
    const currentIndex = tabs.findIndex((tab) => tab.id === settingsUi.tab);
    let nextIndex = currentIndex < 0 ? 0 : currentIndex;
    if (event.key === "ArrowRight") {
      nextIndex = (nextIndex + 1) % tabs.length;
    } else if (event.key === "ArrowLeft") {
      nextIndex = (nextIndex - 1 + tabs.length) % tabs.length;
    } else if (event.key === "Home") {
      nextIndex = 0;
    } else {
      nextIndex = tabs.length - 1;
    }
    const next = tabs[nextIndex];
    if (!next) return;
    event.preventDefault();
    settingsUi.tab = next.id;
    const tablist = event.currentTarget as HTMLElement | null;
    requestAnimationFrame(() => {
      tablist
        ?.querySelectorAll<HTMLButtonElement>('[role="tab"]')
        [nextIndex]?.focus();
    });
  }

  async function submitMuted(event: SubmitEvent) {
    event.preventDefault();
    const value = mutedDraft.trim();
    if (!value || settingsState.pending) return;
    if (await addMutedWord(value)) mutedDraft = "";
  }

  function submitLocalKeyword(event: SubmitEvent) {
    event.preventDefault();
    const value = localKeywordDraft.trim();
    if (!value) return;
    addLocalMutedKeyword(value);
    localKeywordDraft = "";
  }

  function submitLocalRegex(event: SubmitEvent) {
    event.preventDefault();
    const value = regexDraft.trim();
    if (!value) return;
    if (!addLocalMutedRegex(value)) {
      regexError = true;
      return;
    }
    regexError = false;
    regexDraft = "";
  }

  function submitRepostActor(event: SubmitEvent) {
    event.preventDefault();
    const value = repostActorDraft.trim();
    if (!value) return;
    addRepostMutedActor(value);
    repostActorDraft = "";
  }

  async function submitAppPassword(event: SubmitEvent) {
    event.preventDefault();
    const name = appPasswordName.trim();
    if (!name || settingsState.pending) return;
    const created = await createAppPassword(name);
    if (created) {
      createdPassword = created;
      appPasswordName = "";
      copied = false;
    }
  }

  async function downloadRepo() {
    if (exportingRepo) return;
    exportingRepo = true;
    exportError = null;
    try {
      const base64 = await exportRepoCar();
      const binary = atob(base64);
      const bytes = new Uint8Array(binary.length);
      for (let index = 0; index < binary.length; index += 1) {
        bytes[index] = binary.charCodeAt(index);
      }
      const blob = new Blob([bytes], { type: "application/x-car" });
      const url = URL.createObjectURL(blob);
      const link = document.createElement("a");
      link.href = url;
      link.download = `${auth.account?.handle ?? "repo"}.car`;
      link.click();
      URL.revokeObjectURL(url);
    } catch (error) {
      exportError = t("settings.account.exportError", {
        detail: toAppError(error, "settings").detail ?? "",
      });
    } finally {
      exportingRepo = false;
    }
  }

  async function copyPassword() {
    if (!createdPassword) return;
    copied = await copyToClipboard(createdPassword.password);
  }

  function clearLocalCache(): void {
    clearFeedCache();
    cacheCleared = true;
  }
</script>

<svelte:window onkeydown={handleRecordKeydown} />

{#snippet toggle(
  checked: boolean,
  onToggle: () => void,
  label: string,
)}
  <Switch
    checked={checked}
    onCheckedChange={onToggle}
    aria-label={label}
  />
{/snippet}

<Dialog.Root bind:open={settingsUi.open}>
  <Dialog.Content class={settingsDialogClass("large")}>
    <Dialog.Header>
      <Dialog.Title>{t("settings.title")}</Dialog.Title>
    </Dialog.Header>

    <div
      class="flex shrink-0 flex-wrap gap-1 border-b border-line pb-2"
      role="tablist"
      aria-label={t("settings.title")}
      tabindex="-1"
      onkeydown={handleTabKeydown}
    >
      {#each tabs as tab (tab.id)}
        <button
          type="button"
          role="tab"
          aria-selected={settingsUi.tab === tab.id}
          tabindex={settingsUi.tab === tab.id ? 0 : -1}
          onclick={() => (settingsUi.tab = tab.id)}
          class={cn(
            "h-8 rounded-lg px-3 text-xs transition-colors",
            settingsUi.tab === tab.id
              ? "bg-panel-2 font-medium text-ink"
              : "text-ink-muted hover:bg-panel-2 hover:text-ink",
          )}
        >
          {t(tab.labelKey)}
        </button>
      {/each}
    </div>

    <div class="relative shrink-0 pb-1">
      <SearchIcon
        class="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-ink-faint"
      />
      <Input
        bind:value={settingsQuery}
        placeholder={t("settings.searchPlaceholder")}
        aria-label={t("settings.searchPlaceholder")}
        class="h-9 rounded-lg border-line bg-panel-2 pl-9 pr-3 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
      />
    </div>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-5 overflow-x-hidden overflow-y-auto pr-3">
      {#if settingsQuery.trim()}
        {#if settingsSearchResults.length === 0}
          <p class="py-6 text-center text-sm text-ink-faint">
            {t("settings.searchEmpty")}
          </p>
        {:else}
          <div class="flex flex-col gap-1.5">
            {#each settingsSearchResults as result (`${result.tab}:${result.labelKey}`)}
              <button
                type="button"
                onclick={() => {
                  settingsUi.tab = result.tab;
                  settingsQuery = "";
                }}
                class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5 text-left transition-colors hover:bg-panel-2"
              >
                <span class="min-w-0 truncate text-sm text-ink">
                  {t(result.labelKey)}
                </span>
                <span class="shrink-0 text-xs text-ink-faint">
                  {result.tabKey ? t(result.tabKey) : ""}
                </span>
              </button>
            {/each}
          </div>
        {/if}
      {:else if auth.status === "ready" &&
        settingsUi.tab !== "appearance" &&
        settingsUi.tab !== "moderation" &&
        settingsUi.tab !== "shortcuts" &&
        (!settingsState.loaded || settingsState.loading)}
        <div class="flex items-center gap-2 py-8 text-xs text-ink-faint">
          <Spinner class="size-4 animate-spin" />
          {t("settings.loading")}
        </div>
      {:else if settingsUi.tab === "appearance"}
        <ThemeSettingsPanel />
      {:else if settingsUi.tab === "moderation"}
        <ModerationSettingsPanel />
      {:else if settingsUi.tab === "notifications"}
        {#if settingsState.errors.notifications}
          <p class="text-xs leading-relaxed text-danger">
            {settingsState.errors.notifications}
          </p>
        {/if}

        <section class="flex flex-col gap-3">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.desktop.heading")}
          </h2>
          <div
            class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
          >
            <div class="min-w-0">
              <div class="text-sm text-ink">
                {t("settings.desktop.enable")}
              </div>
              <div class="text-xs text-ink-faint">
                {t("settings.desktop.description")}
              </div>
            </div>
            {@render toggle(
              desktopNotifications.enabled,
              () =>
                setDesktopNotificationsEnabled(!desktopNotifications.enabled),
              t("settings.desktop.enable"),
            )}
          </div>
          <div>
            <Button
              variant="outline"
              size="sm"
              onclick={() => void sendTestDesktopNotification()}
              class="h-8 rounded-lg border-line px-3 text-xs"
            >
              {t("settings.desktop.test")}
            </Button>
          </div>
        </section>

        <section class="flex flex-col gap-3">
          <div>
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.notifications.types")}
            </h2>
            <p class="text-xs text-ink-faint">
              {t("settings.notifications.typesDescription")}
            </p>
          </div>
          {#if settingsState.notificationPrefs}
            <div class="flex flex-col gap-1.5">
              {#each NOTIFICATION_PREF_NAMES as name (name)}
                {@const pref = settingsState.notificationPrefs[name]}
                {@const include = "include" in pref ? pref.include : null}
                <div
                  class="flex flex-wrap items-center gap-3 rounded-lg border border-line px-3.5 py-2.5"
                >
                  <span class="min-w-28 flex-1 text-sm text-ink">
                    {t(`settings.notificationType.${name}`)}
                  </span>
                  <label class="flex items-center gap-2 text-xs text-ink-muted">
                    <span>{t("settings.notifications.receive")}</span>
                    {@render toggle(
                      pref.list || pref.push,
                      () =>
                        void updateNotificationPref(name, {
                          list: !(pref.list || pref.push),
                          push: !(pref.list || pref.push),
                        }),
                      `${t(`settings.notificationType.${name}`)} · ${t("settings.notifications.receive")}`,
                    )}
                  </label>
                  {#if include !== null}
                    <label class="flex items-center gap-2 text-xs text-ink-muted">
                      <span>{t("settings.notifications.from")}</span>
                      <Select.Root
                        type="single"
                        value={include}
                        items={notificationIncludeItems}
                        onValueChange={(value) =>
                          void updateNotificationPref(name, {
                            include: value === "follows" ? "follows" : "all",
                          })}
                      >
                        <Select.Trigger
                          size="sm"
                          class="w-56"
                          aria-label={`${t(`settings.notificationType.${name}`)} · ${t("settings.notifications.from")}`}
                        >
                          <Select.Value />
                        </Select.Trigger>
                        <Select.Content>
                          <Select.Group>
                            <Select.Item
                              value="all"
                              label={t("settings.fromEveryone")}
                            >
                              {t("settings.fromEveryone")}
                            </Select.Item>
                            <Select.Item
                              value="follows"
                              label={t("settings.fromFollows")}
                            >
                              {t("settings.fromFollows")}
                            </Select.Item>
                          </Select.Group>
                        </Select.Content>
                      </Select.Root>
                    </label>
                  {/if}
                </div>
              {/each}
            </div>
          {/if}
        </section>
      {:else if settingsUi.tab === "chat"}
        {#if settingsState.errors.chat}
          <p class="text-xs leading-relaxed text-danger">
            {settingsState.errors.chat}
          </p>
        {/if}
        <p class="text-xs leading-relaxed text-ink-faint">
          {t("settings.chat.description")}
        </p>
        {#if settingsState.chat}
          {#each [{ key: "allowIncoming", labelKey: "settings.chat.allowIncoming" }, { key: "allowGroupInvites", labelKey: "settings.chat.allowGroupInvites" }] as row (row.key)}
            {@const current =
              row.key === "allowIncoming"
                ? settingsState.chat.allowIncoming
                : settingsState.chat.allowGroupInvites}
            <section class="flex flex-col gap-3">
              <h2 class="text-xs font-medium text-ink-muted">
                {t(row.labelKey)}
              </h2>
              <ToggleGroup.Root
                type="single"
                value={current}
                onValueChange={(value) => {
                  if (allowOptions.some((option) => option.id === value)) {
                    void setChatSettings({ [row.key]: value });
                  }
                }}
                variant="outline"
                size="sm"
                class="w-full"
                aria-label={t(row.labelKey)}
              >
                {#each allowOptions as option (option.id)}
                  <ToggleGroup.Item
                    value={option.id}
                    aria-label={`${t(row.labelKey)}: ${t(option.labelKey)}`}
                    class="flex-1"
                  >
                    {t(option.labelKey)}
                  </ToggleGroup.Item>
                {/each}
              </ToggleGroup.Root>
            </section>
          {/each}
        {/if}
        {#if settingsState.chatNotifications}
          {@const chatNotif = settingsState.chatNotifications}
          <p class="text-xs leading-relaxed text-ink-faint">
            {t("settings.chat.notificationDescription")}
          </p>
          {#each chatNotificationRows as row (row.key)}
            {@const pref =
              row.key === "chat" ? chatNotif.chat : chatNotif.chatRequest}
            <section class="flex flex-col gap-3">
              <div class="flex items-center justify-between gap-3">
                <h2 class="text-xs font-medium text-ink-muted">
                  {t(row.labelKey)}
                </h2>
                <div class="flex items-center gap-2">
                  <span class="text-xs text-ink-muted">
                    {t("settings.chat.push")}
                  </span>
                  {@render toggle(
                    pref.push,
                    () =>
                      void updateChatNotificationPref(row.key, {
                        push: !pref.push,
                      }),
                    `${t(row.labelKey)} · ${t("settings.chat.push")}`,
                  )}
                </div>
              </div>
              <ToggleGroup.Root
                type="single"
                value={pref.include}
                onValueChange={(value) => {
                  if (value === "all" || value === "follows") {
                    void updateChatNotificationPref(row.key, {
                      include: value,
                    });
                  }
                }}
                variant="outline"
                size="sm"
                class="w-full"
                aria-label={t(row.labelKey)}
              >
                {#each chatNotificationIncludes as option (option.id)}
                  <ToggleGroup.Item
                    value={option.id}
                    aria-label={`${t(row.labelKey)}: ${t(option.labelKey)}`}
                    class="flex-1"
                  >
                    {t(option.labelKey)}
                  </ToggleGroup.Item>
                {/each}
              </ToggleGroup.Root>
            </section>
          {/each}
        {/if}
      {:else if settingsUi.tab === "post"}
        {#if settingsState.errors.post}
          <p class="text-xs leading-relaxed text-danger">
            {settingsState.errors.post}
          </p>
        {/if}
        {#if settingsState.postInteraction}
          {@const postPref = settingsState.postInteraction}
          <p class="text-xs leading-relaxed text-ink-faint">
            {t("settings.post.description")}
          </p>
          <section class="flex flex-col gap-3">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.post.defaultReply")}
            </h2>
            <ToggleGroup.Root
              type="single"
              value={postPref.replyRestriction}
              onValueChange={(value) => {
                if (REPLY_RESTRICTIONS.some((option) => option.id === value)) {
                  void setPostInteractionReplyRestriction(value as ReplyRestriction);
                }
              }}
              variant="outline"
              size="sm"
              class="w-full"
              aria-label={t("settings.post.defaultReply")}
            >
              {#each REPLY_RESTRICTIONS as option (option.id)}
                <ToggleGroup.Item value={option.id} class="flex-1">
                  {t(option.labelKey)}
                </ToggleGroup.Item>
              {/each}
            </ToggleGroup.Root>
          </section>
        {/if}
      {:else if settingsUi.tab === "muted"}
        {#if settingsState.errors.muted}
          <p class="text-xs leading-relaxed text-danger">
            {settingsState.errors.muted}
          </p>
        {/if}
        <p class="text-xs leading-relaxed text-ink-faint">
          {t("settings.muted.description")}
        </p>
        <form onsubmit={submitMuted} class="flex items-center gap-2">
          <Input
            bind:value={mutedDraft}
            placeholder={t("settings.muted.placeholder")}
            aria-label={`${t("settings.tabs.muted")} · ${t("settings.muted.placeholder")}`}
            class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
          />
          <Button
            type="submit"
            size="sm"
            disabled={settingsState.pending !== null || !mutedDraft.trim()}
            class="h-9 shrink-0 rounded-lg px-3 text-sm"
          >
            {t("settings.muted.add")}
          </Button>
        </form>
        {#if settingsState.mutedWords}
          {#if settingsState.mutedWords.length === 0}
            <p class="text-xs text-ink-faint">{t("settings.muted.empty")}</p>
          {:else}
            <div class="flex flex-col gap-1.5">
              {#each settingsState.mutedWords as word (word.id || word.value)}
                <div
                  class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
                >
                  <span class="min-w-0 flex-1 truncate text-sm text-ink">
                    {word.value}
                  </span>
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={settingsState.pending !== null}
                    onclick={() => void removeMutedWord(word)}
                    class="h-8 shrink-0 rounded-md border-line px-3 text-xs text-ink hover:bg-panel-2"
                  >
                    {t("settings.muted.remove")}
                  </Button>
                </div>
              {/each}
            </div>
          {/if}
        {/if}
        <section class="flex flex-col gap-3">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.local.keywordMutes")}
          </h2>
          <p class="text-xs leading-relaxed text-ink-faint">
            {t("settings.local.keywordMutesDescription")}
          </p>
          <form onsubmit={submitLocalKeyword} class="flex items-center gap-2">
            <Input
              bind:value={localKeywordDraft}
              placeholder={t("settings.local.keywordPlaceholder")}
              aria-label={`${t("settings.local.keywordMutes")} · ${t("settings.local.keywordPlaceholder")}`}
              class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
            />
            <Button
              type="submit"
              size="sm"
              disabled={!localKeywordDraft.trim()}
              class="h-9 shrink-0 rounded-lg px-3 text-sm"
            >
              {t("settings.muted.add")}
            </Button>
          </form>
          {#if localPrefs.localMutedKeywords.length === 0}
            <p class="text-xs text-ink-faint">
              {t("settings.local.keywordEmpty")}
            </p>
          {:else}
            <div class="flex flex-col gap-1.5">
              {#each localPrefs.localMutedKeywords as keyword (keyword)}
                <div
                  class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
                >
                  <span class="min-w-0 flex-1 truncate text-sm text-ink">
                    {keyword}
                  </span>
                  <Button
                    variant="outline"
                    size="sm"
                    onclick={() => removeLocalMutedKeyword(keyword)}
                    class="h-8 shrink-0 rounded-md border-line px-3 text-xs text-ink hover:bg-panel-2"
                  >
                    {t("settings.muted.remove")}
                  </Button>
                </div>
              {/each}
            </div>
          {/if}
        </section>
        <section class="flex flex-col gap-3">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.local.regexMutes")}
          </h2>
          <p class="text-xs leading-relaxed text-ink-faint">
            {t("settings.local.regexMutesDescription")}
          </p>
          <form onsubmit={submitLocalRegex} class="flex items-center gap-2">
            <Input
              bind:value={regexDraft}
              placeholder={t("settings.local.regexPlaceholder")}
              aria-label={t("settings.local.regexPlaceholder")}
              class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
            />
            <Button
              type="submit"
              size="sm"
              disabled={!regexDraft.trim()}
              class="h-9 shrink-0 rounded-lg px-3 text-sm"
            >
              {t("settings.muted.add")}
            </Button>
          </form>
          {#if regexError}
            <p class="text-xs leading-relaxed text-danger">
              {t("settings.local.regexInvalid")}
            </p>
          {/if}
          {#if localPrefs.localMutedRegexes.length === 0}
            <p class="text-xs text-ink-faint">
              {t("settings.local.regexEmpty")}
            </p>
          {:else}
            <div class="flex flex-col gap-1.5">
              {#each localPrefs.localMutedRegexes as pattern (pattern)}
                <div
                  class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
                >
                  <span class="min-w-0 flex-1 truncate font-mono text-xs text-ink">
                    {pattern}
                  </span>
                  <Button
                    variant="outline"
                    size="sm"
                    onclick={() => removeLocalMutedRegex(pattern)}
                    class="h-8 shrink-0 rounded-md border-line px-3 text-xs text-ink hover:bg-panel-2"
                  >
                    {t("settings.muted.remove")}
                  </Button>
                </div>
              {/each}
            </div>
          {/if}
        </section>
        <section class="flex flex-col gap-3">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.local.repostMutes")}
          </h2>
          <p class="text-xs leading-relaxed text-ink-faint">
            {t("settings.local.repostMutesDescription")}
          </p>
          <form onsubmit={submitRepostActor} class="flex items-center gap-2">
            <Input
              bind:value={repostActorDraft}
              placeholder={t("settings.local.repostPlaceholder")}
              aria-label={t("settings.local.repostPlaceholder")}
              class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
            />
            <Button
              type="submit"
              size="sm"
              disabled={!repostActorDraft.trim()}
              class="h-9 shrink-0 rounded-lg px-3 text-sm"
            >
              {t("settings.muted.add")}
            </Button>
          </form>
          {#if localPrefs.repostMutedActors.length === 0}
            <p class="text-xs text-ink-faint">
              {t("settings.local.repostEmpty")}
            </p>
          {:else}
            <div class="flex flex-col gap-1.5">
              {#each localPrefs.repostMutedActors as actor (actor)}
                <div
                  class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
                >
                  <span class="min-w-0 flex-1 truncate text-sm text-ink">
                    @{actor}
                  </span>
                  <Button
                    variant="outline"
                    size="sm"
                    onclick={() => removeRepostMutedActor(actor)}
                    class="h-8 shrink-0 rounded-md border-line px-3 text-xs text-ink hover:bg-panel-2"
                  >
                    {t("settings.muted.remove")}
                  </Button>
                </div>
              {/each}
            </div>
          {/if}
        </section>
      {:else if settingsUi.tab === "display"}
        {#if settingsState.errors.display}
          <p class="text-xs leading-relaxed text-danger">
            {settingsState.errors.display}
          </p>
        {/if}
        <section class="flex flex-col gap-3">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("layout.deckDisplay")}
          </h2>
          <p class="text-xs leading-relaxed text-ink-faint">
            {t("settings.display.deckDisplayDescription")}
          </p>
          <ToggleGroup.Root
            type="single"
            value={deckDisplay.mode}
            onValueChange={(value) => {
              if (value === "columns" || value === "tiles") {
                setDeckDisplayMode(value);
              }
            }}
            variant="outline"
            size="sm"
            class="w-full"
            aria-label={t("layout.deckDisplay")}
          >
            <ToggleGroup.Item value="columns" class="flex-1 gap-1.5">
              <Columns3 />
              {t("layout.deckColumns")}
            </ToggleGroup.Item>
            <ToggleGroup.Item value="tiles" class="flex-1 gap-1.5">
              <LayoutGrid />
              {t("layout.deckTiles")}
            </ToggleGroup.Item>
          </ToggleGroup.Root>
        </section>
        <section class="flex flex-col gap-3">
          <div
            class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
          >
            <span class="min-w-0">
              <span class="block text-sm text-ink">
                {t("settings.local.openInDeckDirectly")}
              </span>
              <span class="mt-0.5 block text-xs leading-relaxed text-ink-faint">
                {t("settings.local.openInDeckDirectlyDescription")}
              </span>
            </span>
            {@render toggle(
              localPrefs.openInDeckDirectly,
              () =>
                setLocalPref(
                  "openInDeckDirectly",
                  !localPrefs.openInDeckDirectly,
                ),
              t("settings.local.openInDeckDirectly"),
            )}
          </div>
        </section>
        {#if settingsState.display}
          <section class="flex flex-col gap-3">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.display.homeFeed")}
            </h2>
            {#each feedDisplayRows as row (row.key)}
              {@const checked = settingsState.display.feedView[row.key]}
              <div
                class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
              >
                <span class="text-sm text-ink">{t(row.labelKey)}</span>
                {@render toggle(
                  checked,
                  () => void updateFeedViewPref({ [row.key]: !checked }),
                  t(row.labelKey),
                )}
              </div>
            {/each}
          </section>
          <section class="flex flex-col gap-3">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.display.threadSort")}
            </h2>
            <Select.Root
              type="single"
              value={settingsState.display.threadView.sort}
              items={threadSortItems}
              onValueChange={(value) => void setThreadSort(value)}
            >
              <Select.Trigger
                class="w-full"
                aria-label={t("settings.display.threadSort")}
              >
                <Select.Value />
              </Select.Trigger>
              <Select.Content>
                <Select.Group>
                  {#each THREAD_SORTS as sort (sort)}
                    <Select.Item
                      value={sort}
                      label={t(`settings.display.sort.${sort}`)}
                    >
                      {t(`settings.display.sort.${sort}`)}
                    </Select.Item>
                  {/each}
                </Select.Group>
              </Select.Content>
            </Select.Root>
          </section>
        {/if}
      {:else if settingsUi.tab === "content"}
        {#if settingsState.errors.content}
          <p class="text-xs leading-relaxed text-danger">
            {settingsState.errors.content}
          </p>
        {/if}
        {#if settingsState.content}
          {@const content = settingsState.content}
          <div
            class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
          >
            <span class="text-sm text-ink">
              {t("settings.content.adult")}
            </span>
            {@render toggle(
              content.adultContentEnabled,
              () => void setAdultContentEnabled(!content.adultContentEnabled),
              t("settings.content.adult"),
            )}
          </div>
          <section class="flex flex-col gap-3">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.content.labels")}
            </h2>
            {#each CONTENT_LABELS as label (label)}
              <div
                class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
              >
                <span class="text-sm text-ink">
                  {t(`settings.label.${label}`)}
                </span>
                <Select.Root
                  type="single"
                  value={labelVisibility(settingsState.content, label)}
                  items={contentVisibilityItems}
                  onValueChange={(value) =>
                    void setContentLabelVisibility(label, value)}
                >
                  <Select.Trigger
                    size="sm"
                    class="w-32"
                    aria-label={t(`settings.label.${label}`)}
                  >
                    <Select.Value />
                  </Select.Trigger>
                  <Select.Content>
                    <Select.Group>
                      {#each CONTENT_VISIBILITIES as visibility (visibility)}
                        <Select.Item
                          value={visibility}
                          label={t(`settings.visibility.${visibility}`)}
                        >
                          {t(`settings.visibility.${visibility}`)}
                        </Select.Item>
                      {/each}
                    </Select.Group>
                  </Select.Content>
                </Select.Root>
              </div>
            {/each}
          </section>
        {/if}
        {#if settingsState.verification}
          {@const hideBadges = settingsState.verification.hideBadges}
          <div
            class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
          >
            <span class="text-sm text-ink">
              {t("settings.verification.hideBadges")}
            </span>
            {@render toggle(
              hideBadges,
              () => void setHideVerificationBadges(!hideBadges),
              t("settings.verification.hideBadges"),
            )}
          </div>
        {/if}
        {#if settingsState.interests}
          {@const currentInterests = settingsState.interests.tags ?? []}
          <section class="flex flex-col gap-3">
            <div>
              <h2 class="text-xs font-medium text-ink-muted">
                {t("settings.interests.title")}
              </h2>
              <p class="text-xs text-ink-faint">
                {t("settings.interests.description")}
              </p>
            </div>
            <DropdownMenu.Root>
              <DropdownMenu.Trigger>
                {#snippet child({ props })}
                  <Button
                    {...props}
                    variant="outline"
                    size="sm"
                    aria-label={t("settings.interests.title")}
                    class="h-8 w-full justify-between gap-2 rounded-lg border-line px-3 text-xs font-normal text-ink hover:bg-panel-2"
                  >
                    <span class="min-w-0 truncate">
                      {currentInterests.length === 0
                        ? t("settings.interests.title")
                        : currentInterests
                            .map((tag) => t(`settings.interest.${tag}`))
                            .join(", ")}
                    </span>
                    <ChevronDown class="shrink-0 text-ink-muted" />
                  </Button>
                {/snippet}
              </DropdownMenu.Trigger>
              <DropdownMenu.Content align="start" class="w-56">
                {#each INTEREST_TAGS as interest (interest)}
                  <DropdownMenu.CheckboxItem
                    checked={currentInterests.includes(interest)}
                    onCheckedChange={() => toggleInterest(interest)}
                  >
                    {t(`settings.interest.${interest}`)}
                  </DropdownMenu.CheckboxItem>
                {/each}
              </DropdownMenu.Content>
            </DropdownMenu.Root>
          </section>
        {/if}
        <section class="flex flex-col gap-3">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.local.heading")}
          </h2>
          {#each localToggleRows as row (row.key)}
            <div
              class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
            >
              <span class="text-sm text-ink">{t(row.labelKey)}</span>
              {@render toggle(
                localPrefs[row.key],
                () => setLocalPref(row.key, !localPrefs[row.key]),
                t(row.labelKey),
              )}
            </div>
          {/each}
          <div class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5">
            <span class="text-sm text-ink">
              {t("settings.local.translationLanguage")}
            </span>
            <Select.Root
              type="single"
              value={localPrefs.translationLanguage}
              items={translationLanguageItems}
              onValueChange={(value) =>
                setLocalPref("translationLanguage", value)}
            >
              <Select.Trigger
                size="sm"
                class="w-36"
                aria-label={t("settings.local.translationLanguage")}
              >
                <Select.Value />
              </Select.Trigger>
              <Select.Content>
                <Select.Group>
                  {#each LANGUAGE_OPTIONS.filter((option) => option.id) as option (option.id)}
                    <Select.Item value={option.id} label={t(option.labelKey)}>
                      {t(option.labelKey)}
                    </Select.Item>
                  {/each}
                </Select.Group>
              </Select.Content>
            </Select.Root>
          </div>
          <div class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5">
            <span class="text-sm text-ink">
              {t("settings.local.imageLayout")}
            </span>
            <Select.Root
              type="single"
              value={localPrefs.imageLayoutMode}
              items={imageLayoutItems}
              onValueChange={(value) =>
                setLocalPref(
                  "imageLayoutMode",
                  value === "horizontal" ? "horizontal" : "grid",
                )}
            >
              <Select.Trigger
                size="sm"
                class="w-52"
                aria-label={t("settings.local.imageLayout")}
              >
                <Select.Value />
              </Select.Trigger>
              <Select.Content>
                <Select.Group>
                  <Select.Item
                    value="grid"
                    label={t("settings.local.imageLayoutGrid")}
                  >
                    {t("settings.local.imageLayoutGrid")}
                  </Select.Item>
                  <Select.Item
                    value="horizontal"
                    label={t("settings.local.imageLayoutHorizontal")}
                  >
                    {t("settings.local.imageLayoutHorizontal")}
                  </Select.Item>
                </Select.Group>
              </Select.Content>
            </Select.Root>
          </div>
          <div class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5">
            <span class="text-sm text-ink">
              {t("settings.local.defaultPostLanguage")}
            </span>
            <Select.Root
              type="single"
              value={localPrefs.defaultPostLanguage || "auto"}
              items={defaultPostLanguageItems}
              onValueChange={(value) =>
                setLocalPref("defaultPostLanguage", value === "auto" ? "" : value)}
            >
              <Select.Trigger
                size="sm"
                class="w-36"
                aria-label={t("settings.local.defaultPostLanguage")}
              >
                <Select.Value />
              </Select.Trigger>
              <Select.Content>
                <Select.Group>
                  {#each LANGUAGE_OPTIONS as option (option.id)}
                    <Select.Item
                      value={option.id || "auto"}
                      label={t(option.labelKey)}
                    >
                      {t(option.labelKey)}
                    </Select.Item>
                  {/each}
                </Select.Group>
              </Select.Content>
            </Select.Root>
          </div>
          <div
            class="flex flex-col gap-1.5 rounded-lg border border-line px-3.5 py-2.5"
          >
            <span class="text-sm text-ink">
              {t("settings.local.contentLanguages")}
            </span>
            <span class="text-xs leading-relaxed text-ink-faint">
              {t("settings.local.contentLanguagesDescription")}
            </span>
            <ToggleGroup.Root
              type="multiple"
              value={localPrefs.contentLanguages.filter((language) =>
                LANGUAGE_OPTIONS.some((option) => option.id === language),
              )}
              onValueChange={(next) => {
                for (const option of LANGUAGE_OPTIONS) {
                  if (!option.id) continue;
                  const had = localPrefs.contentLanguages.includes(option.id);
                  const has = next.includes(option.id);
                  if (had !== has) toggleContentLanguage(option.id);
                }
              }}
              variant="outline"
              size="sm"
              class="flex-wrap"
              aria-label={t("settings.local.contentLanguages")}
            >
              {#each LANGUAGE_OPTIONS.filter((option) => option.id) as option (option.id)}
                <ToggleGroup.Item value={option.id}>
                  {t(option.labelKey)}
                </ToggleGroup.Item>
              {/each}
            </ToggleGroup.Root>
          </div>
        </section>
      {:else if settingsUi.tab === "shortcuts"}
        <section class="flex flex-col gap-3">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.shortcuts.heading")}
          </h2>
          <p class="text-xs leading-relaxed text-ink-faint">
            {t("settings.shortcuts.description")}
          </p>
          {#if keybindingError}
            <p class="text-xs leading-relaxed text-danger">
              {keybindingError}
            </p>
          {/if}
          {#each KEYBINDING_ITEMS as item (item.id)}
            {@const recording = recordingId === item.id}
            <div
              class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
            >
              <span class="min-w-0 flex-1 truncate text-sm text-ink">
                {t(item.labelKey)}
              </span>
              <div class="flex shrink-0 items-center gap-2">
                {#if recording}
                  <span class="flex items-center gap-1">
                    {#if recordedChords.length === 0}
                      <span class="text-xs text-ink-faint">
                        {t("settings.shortcuts.pressKeys")}
                      </span>
                    {:else}
                      {#each keysForBinding(formatRecordedBinding()) as key (key)}
                        <kbd class="keycap">{key}</kbd>
                      {/each}
                    {/if}
                  </span>
                  <Button
                    variant="outline"
                    size="sm"
                    onclick={cancelRecording}
                    class="h-7 rounded-md border-line px-2 text-xs"
                  >
                    {t("common.cancel")}
                  </Button>
                {:else}
                  <span class="flex items-center gap-1">
                    {#each keysForBinding(bindingFor(item.id)) as key (key)}
                      <kbd class="keycap">{key}</kbd>
                    {/each}
                  </span>
                  <Button
                    variant="outline"
                    size="sm"
                    onclick={() => beginRecording(item.id)}
                    aria-label={`${t("settings.shortcuts.change")}: ${t(item.labelKey)} (${keysForBinding(bindingFor(item.id)).join("+")})`}
                    class="h-7 rounded-md border-line px-2 text-xs"
                  >
                    {t("settings.shortcuts.change")}
                  </Button>
                  {#if keybindingsState.overrides[item.id]}
                    <Button
                      variant="ghost"
                      size="sm"
                      onclick={() => resetKeybinding(item.id)}
                      aria-label={`${t("settings.shortcuts.reset")}: ${t(item.labelKey)} (${keysForBinding(bindingFor(item.id)).join("+")})`}
                      class="h-7 rounded-md px-2 text-xs text-ink-muted hover:text-ink"
                    >
                      {t("settings.shortcuts.reset")}
                    </Button>
                  {/if}
                {/if}
              </div>
            </div>
          {/each}
          <div class="flex justify-end">
            <Button
              variant="outline"
              size="sm"
              onclick={resetAllKeybindings}
              class="h-8 rounded-lg border-line px-3 text-xs"
            >
              {t("settings.shortcuts.resetAll")}
            </Button>
          </div>
        </section>
      {:else if settingsUi.tab === "account"}
        {#if settingsState.errors.account}
          <p class="text-xs leading-relaxed text-danger">
            {settingsState.errors.account}
          </p>
        {/if}
        <section class="flex flex-col gap-3">
          <div
            class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
          >
            <span class="text-xs text-ink-muted">
              {t("settings.account.handle")}
            </span>
            <span class="truncate text-sm text-ink">
              @{auth.account?.handle ?? ""}
            </span>
          </div>
          <div
            class="flex flex-col gap-1 rounded-lg border border-line px-3.5 py-2.5"
          >
            <span class="text-xs text-ink-muted">
              {t("settings.account.did")}
            </span>
            <span class="break-all font-mono text-xs text-ink">
              {auth.account?.did ?? ""}
            </span>
          </div>
        </section>

        {#if settingsState.accountEmail}
          <section class="flex flex-col gap-3">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.account.email")}
            </h2>
            {#if settingsState.authKind === "oauth" ||
            settingsState.authKind === "password"}
              <p class="text-xs leading-relaxed text-ink-faint">
                {settingsState.authKind === "oauth"
                  ? t("settings.account.oauthEmailNote")
                  : t("settings.account.passwordEmailNote")}
              </p>
              {#if settingsState.accountEmail.email}
                <div
                  class="rounded-lg border border-line px-3.5 py-2.5 text-xs text-ink-faint"
                >
                  {settingsState.accountEmail.email}
                </div>
              {/if}
            {:else if settingsState.accountEmail.email}
              <div
                class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
              >
                <div class="min-w-0">
                  <div class="text-sm text-ink">
                    {t("settings.account.email2fa")}
                  </div>
                  <div class="truncate text-xs text-ink-faint">
                    {settingsState.accountEmail.email}
                  </div>
                </div>
                {@render toggle(
                  settingsState.accountEmail.emailAuthFactor,
                  () =>
                    void setEmailAuthFactor(
                      !settingsState.accountEmail?.emailAuthFactor,
                    ),
                  t("settings.account.email2fa"),
                )}
              </div>
            {:else}
              <p class="text-xs text-ink-faint">
                {t("settings.account.emailMissing")}
              </p>
            {/if}
          </section>
        {/if}

        <section class="flex flex-col gap-3">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.account.data")}
          </h2>
          <p class="text-xs leading-relaxed text-ink-faint">
            {t("settings.account.exportRepoDescription")}
          </p>
          <div>
            <Button
              variant="outline"
              size="sm"
              disabled={exportingRepo}
              onclick={() => void downloadRepo()}
              class="h-8 rounded-lg border-line px-3 text-xs"
            >
              {exportingRepo
                ? t("settings.account.exporting")
                : t("settings.account.exportRepo")}
            </Button>
          </div>
          {#if exportError}
            <p class="text-xs leading-relaxed text-danger">{exportError}</p>
          {/if}
          <div class="flex flex-wrap items-center gap-2">
            <Button
              variant="outline"
              size="sm"
              onclick={clearLocalCache}
              class="h-8 rounded-lg border-line px-3 text-xs"
            >
              {t("settings.account.clearCache")}
            </Button>
            {#if cacheCleared}
              <span class="text-xs text-ink-faint">
                {t("settings.account.cacheCleared")}
              </span>
            {/if}
          </div>
        </section>

        <section class="flex flex-col gap-3">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.account.backupTitle")}
          </h2>
          <p class="text-xs leading-relaxed text-ink-faint">
            {t("settings.account.backupDescription")}
          </p>
          <div class="flex flex-wrap items-center gap-2">
            <Button
              variant="outline"
              size="sm"
              onclick={exportSettingsFile}
              class="h-8 rounded-lg border-line px-3 text-xs"
            >
              {t("settings.account.exportSettings")}
            </Button>
            <Button
              variant="outline"
              size="sm"
              onclick={() => importInput?.click()}
              class="h-8 rounded-lg border-line px-3 text-xs"
            >
              {t("settings.account.importSettings")}
            </Button>
            <input
              bind:this={importInput}
              type="file"
              accept="application/json,.json"
              class="hidden"
              onchange={importSettingsFile}
            />
          </div>
          {#if backupError}
            <p class="text-xs leading-relaxed text-danger">{backupError}</p>
          {/if}
        </section>

        <section class="flex flex-col gap-3">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("support.title")}
          </h2>
          <div>
            <Button
              variant="outline"
              size="sm"
              onclick={openSupportDialog}
              class="h-8 rounded-lg border-line px-3 text-xs"
            >
              {t("support.open")}
            </Button>
          </div>
        </section>

        <section class="flex flex-col gap-3">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.account.appPasswords")}
          </h2>
          {#if settingsState.authKind === "oauth"}
            <p class="text-xs leading-relaxed text-ink-faint">
              {t("settings.account.oauthAppPasswordsNote")}
            </p>
          {:else if settingsState.authKind === "password"}
            <p class="text-xs leading-relaxed text-ink-faint">
              {t("settings.account.passwordAppPasswordsNote")}
            </p>
            {#if settingsState.appPasswords}
              {#if settingsState.appPasswords.length === 0}
                <p class="text-xs text-ink-faint">
                  {t("settings.account.emptyPasswords")}
                </p>
              {:else}
                <div class="flex flex-col gap-1.5">
                  {#each settingsState.appPasswords as password (password.name)}
                    <div
                      class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
                    >
                      <div class="min-w-0 flex-1">
                        <div class="truncate text-sm text-ink">
                          {password.name}
                        </div>
                        <div class="text-xs text-ink-faint">
                          {formatRelativeTime(password.createdAt)}
                        </div>
                      </div>
                    </div>
                  {/each}
                </div>
              {/if}
            {/if}
          {:else}
            {#if createdPassword}
            <div
              class="flex flex-col gap-2 rounded-lg border border-line bg-panel-2 px-3 py-3"
            >
              <p class="text-xs leading-relaxed text-ink">
                {t("settings.account.createdHint")}
              </p>
              <div class="flex items-center gap-2">
                <code
                  class="min-w-0 flex-1 overflow-x-auto rounded-md bg-canvas px-2 py-1.5 font-mono text-xs text-ink"
                >
                  {createdPassword.password}
                </code>
                <Button
                  variant="outline"
                  size="sm"
                  onclick={() => void copyPassword()}
                  class="h-8 shrink-0 rounded-md border-line px-3 text-xs"
                >
                  {copied
                    ? t("settings.account.copied")
                    : t("settings.account.copy")}
                </Button>
              </div>
            </div>
          {/if}
          <form onsubmit={submitAppPassword} class="flex items-center gap-2">
            <Input
              bind:value={appPasswordName}
              placeholder={t("settings.account.appPasswordName")}
              aria-label={t("settings.account.appPasswordName")}
              class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
            />
            <Button
              type="submit"
              size="sm"
              disabled={settingsState.pending !== null || !appPasswordName.trim()}
              class="h-9 shrink-0 rounded-lg px-3 text-sm"
            >
              {t("settings.account.create")}
            </Button>
          </form>
          {#if settingsState.appPasswords}
            {#if settingsState.appPasswords.length === 0}
              <p class="text-xs text-ink-faint">
                {t("settings.account.emptyPasswords")}
              </p>
            {:else}
              <div class="flex flex-col gap-1.5">
                {#each settingsState.appPasswords as password (password.name)}
                  <div
                    class="flex items-center justify-between gap-3 rounded-lg border border-line px-3.5 py-2.5"
                  >
                    <div class="min-w-0 flex-1">
                      <div class="truncate text-sm text-ink">
                        {password.name}
                      </div>
                      <div class="text-xs text-ink-faint">
                        {formatRelativeTime(password.createdAt)}
                      </div>
                    </div>
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={settingsState.pending !== null}
                      onclick={() => void revokeAppPassword(password.name)}
                      class="h-8 shrink-0 rounded-md border-line px-3 text-xs text-ink hover:bg-panel-2"
                    >
                      {t("settings.account.revoke")}
                    </Button>
                  </div>
                {/each}
              </div>
            {/if}
          {/if}
          {/if}
        </section>
      {/if}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={() => (settingsUi.open = false)}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
