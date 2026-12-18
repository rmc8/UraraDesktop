<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import SearchIcon from "@lucide/svelte/icons/search";
  import ModerationSettingsPanel from "./ModerationSettingsPanel.svelte";
  import ThemeSettingsPanel from "./ThemeSettingsPanel.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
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
  import { LANGUAGE_OPTIONS, REPLY_RESTRICTIONS } from "$lib/domain/composeModel";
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
    { key: "zenMode", labelKey: "settings.local.zenMode" },
    {
      key: "showQuickFilterBar",
      labelKey: "settings.local.quickFilterBar",
    },
    { key: "autoTranslate", labelKey: "settings.local.autoTranslate" },
  ];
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
    { tab: "content", labelKey: "settings.content.adult" },
    { tab: "content", labelKey: "settings.content.labels" },
    { tab: "content", labelKey: "settings.verification.hideBadges" },
    { tab: "content", labelKey: "settings.interests.title" },
    { tab: "content", labelKey: "settings.local.requireAltText" },
    { tab: "content", labelKey: "settings.local.autoplayVideos" },
    { tab: "content", labelKey: "settings.local.reduceMotion" },
    { tab: "content", labelKey: "settings.local.hideReactionCounts" },
    { tab: "content", labelKey: "settings.local.zenMode" },
    { tab: "content", labelKey: "settings.local.quickFilterBar" },
    { tab: "content", labelKey: "settings.local.autoTranslate" },
    { tab: "content", labelKey: "settings.local.translationLanguage" },
    { tab: "content", labelKey: "settings.local.defaultPostLanguage" },
    { tab: "content", labelKey: "settings.local.contentLanguages" },
    { tab: "content", labelKey: "settings.local.imageLayout" },
    { tab: "content", labelKey: "settings.local.regexMutes" },
    { tab: "content", labelKey: "settings.local.repostMutes" },
    { tab: "content", labelKey: "settings.local.keywordMutes" },
    { tab: "moderation", labelKey: "moderation.labelersTitle" },
    { tab: "moderation", labelKey: "moderation.modlistsTitle" },
    { tab: "moderation", labelKey: "moderation.muted" },
    { tab: "moderation", labelKey: "moderation.blocked" },
    { tab: "muted", labelKey: "settings.muted.description" },
    { tab: "muted", labelKey: "settings.local.keywordMutes" },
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
  <button
    type="button"
    role="switch"
    aria-checked={checked}
    aria-label={label}
    onclick={onToggle}
    class={cn(
      "relative inline-flex h-5 w-9 shrink-0 items-center rounded-full border transition-colors",
      checked ? "border-brand bg-brand" : "border-line bg-panel-2",
    )}
  >
    <span
      class={cn(
        "block size-3.5 rounded-full bg-canvas transition-transform",
        checked ? "translate-x-[18px]" : "translate-x-[2px]",
      )}
    ></span>
  </button>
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

    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-4 overflow-y-auto pr-1">
      {#if settingsQuery.trim()}
        {#if settingsSearchResults.length === 0}
          <p class="py-6 text-center text-sm text-ink-faint">
            {t("settings.searchEmpty")}
          </p>
        {:else}
          <div class="flex flex-col gap-1">
            {#each settingsSearchResults as result (`${result.tab}:${result.labelKey}`)}
              <button
                type="button"
                onclick={() => {
                  settingsUi.tab = result.tab;
                  settingsQuery = "";
                }}
                class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2 text-left transition-colors hover:bg-panel-2"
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
          <LoaderCircle class="size-4 animate-spin" />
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

        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.desktop.heading")}
          </h2>
          <div
            class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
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

        <section class="flex flex-col gap-2">
          <div>
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.notifications.types")}
            </h2>
            <p class="text-xs text-ink-faint">
              {t("settings.notifications.typesDescription")}
            </p>
          </div>
          {#if settingsState.notificationPrefs}
            <div class="flex flex-col gap-1">
              {#each NOTIFICATION_PREF_NAMES as name (name)}
                {@const pref = settingsState.notificationPrefs[name]}
                {@const include = "include" in pref ? pref.include : null}
                <div
                  class="flex flex-wrap items-center gap-3 rounded-lg border border-line px-3 py-2"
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
                      t("settings.notifications.receive"),
                    )}
                  </label>
                  {#if include !== null}
                    <label class="flex items-center gap-2 text-xs text-ink-muted">
                      <span>{t("settings.notifications.from")}</span>
                      <select
                        value={include}
                        aria-label={t("settings.notifications.from")}
                        onchange={(event) =>
                          void updateNotificationPref(name, {
                            include:
                              event.currentTarget.value === "follows"
                                ? "follows"
                                : "all",
                          })}
                        class="h-8 rounded-md border border-line bg-panel-2 px-2 text-xs text-ink outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
                      >
                        <option value="all">
                          {t("settings.fromEveryone")}
                        </option>
                        <option value="follows">
                          {t("settings.fromFollows")}
                        </option>
                      </select>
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
            <section class="flex flex-col gap-2">
              <h2 class="text-xs font-medium text-ink-muted">
                {t(row.labelKey)}
              </h2>
              <div
                class="grid grid-cols-3 gap-1 rounded-lg border border-line bg-panel-2 p-1"
                role="group"
                aria-label={t(row.labelKey)}
              >
                {#each allowOptions as option (option.id)}
                  <button
                    type="button"
                    aria-pressed={current === option.id}
                    onclick={() =>
                      void setChatSettings({
                        [row.key]: option.id,
                      })}
                    class={cn(
                      "h-8 rounded-md px-2 text-xs transition-colors",
                      current === option.id
                        ? "bg-brand-soft font-medium text-brand"
                        : "text-ink-muted hover:bg-canvas hover:text-ink",
                    )}
                  >
                    {t(option.labelKey)}
                  </button>
                {/each}
              </div>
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
            <section class="flex flex-col gap-2">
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
                    t("settings.chat.push"),
                  )}
                </div>
              </div>
              <div
                class="grid grid-cols-2 gap-1 rounded-lg border border-line bg-panel-2 p-1"
                role="group"
                aria-label={t(row.labelKey)}
              >
                {#each chatNotificationIncludes as option (option.id)}
                  <button
                    type="button"
                    aria-pressed={pref.include === option.id}
                    onclick={() =>
                      void updateChatNotificationPref(row.key, {
                        include: option.id,
                      })}
                    class={cn(
                      "h-8 rounded-md px-2 text-xs transition-colors",
                      pref.include === option.id
                        ? "bg-brand-soft font-medium text-brand"
                        : "text-ink-muted hover:bg-canvas hover:text-ink",
                    )}
                  >
                    {t(option.labelKey)}
                  </button>
                {/each}
              </div>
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
          <section class="flex flex-col gap-2">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.post.defaultReply")}
            </h2>
            <div
              class="grid grid-cols-2 gap-1 rounded-lg border border-line bg-panel-2 p-1"
              role="group"
              aria-label={t("settings.post.defaultReply")}
            >
              {#each REPLY_RESTRICTIONS as option (option.id)}
                <button
                  type="button"
                  aria-pressed={postPref.replyRestriction === option.id}
                  onclick={() =>
                    void setPostInteractionReplyRestriction(option.id)}
                  class={cn(
                    "h-8 rounded-md px-2 text-xs transition-colors",
                    postPref.replyRestriction === option.id
                      ? "bg-brand-soft font-medium text-brand"
                      : "text-ink-muted hover:bg-canvas hover:text-ink",
                  )}
                >
                  {t(option.labelKey)}
                </button>
              {/each}
            </div>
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
            aria-label={t("settings.muted.placeholder")}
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
            <div class="flex flex-col gap-1">
              {#each settingsState.mutedWords as word (word.id || word.value)}
                <div
                  class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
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
        <section class="flex flex-col gap-2">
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
              aria-label={t("settings.local.keywordPlaceholder")}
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
            <div class="flex flex-col gap-1">
              {#each localPrefs.localMutedKeywords as keyword (keyword)}
                <div
                  class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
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
      {:else if settingsUi.tab === "display"}
        {#if settingsState.errors.display}
          <p class="text-xs leading-relaxed text-danger">
            {settingsState.errors.display}
          </p>
        {/if}
        {#if settingsState.display}
          <section class="flex flex-col gap-2">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.display.homeFeed")}
            </h2>
            {#each feedDisplayRows as row (row.key)}
              {@const checked = settingsState.display.feedView[row.key]}
              <div
                class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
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
          <section class="flex flex-col gap-2">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.display.threadSort")}
            </h2>
            <select
              value={settingsState.display.threadView.sort}
              aria-label={t("settings.display.threadSort")}
              onchange={(event) => void setThreadSort(event.currentTarget.value)}
              class="h-9 w-full rounded-lg border border-line bg-panel-2 px-2 text-sm text-ink outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
            >
              {#each THREAD_SORTS as sort (sort)}
                <option value={sort}>
                  {t(`settings.display.sort.${sort}`)}
                </option>
              {/each}
            </select>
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
            class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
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
          <section class="flex flex-col gap-2">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.content.labels")}
            </h2>
            {#each CONTENT_LABELS as label (label)}
              <div
                class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
              >
                <span class="text-sm text-ink">
                  {t(`settings.label.${label}`)}
                </span>
                <select
                  value={labelVisibility(settingsState.content, label)}
                  aria-label={t(`settings.label.${label}`)}
                  onchange={(event) =>
                    void setContentLabelVisibility(
                      label,
                      event.currentTarget.value,
                    )}
                  class="h-8 rounded-md border border-line bg-panel-2 px-2 text-xs text-ink outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
                >
                  {#each CONTENT_VISIBILITIES as visibility (visibility)}
                    <option value={visibility}>
                      {t(`settings.visibility.${visibility}`)}
                    </option>
                  {/each}
                </select>
              </div>
            {/each}
          </section>
        {/if}
        {#if settingsState.verification}
          {@const hideBadges = settingsState.verification.hideBadges}
          <div
            class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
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
          <section class="flex flex-col gap-2">
            <div>
              <h2 class="text-xs font-medium text-ink-muted">
                {t("settings.interests.title")}
              </h2>
              <p class="text-xs text-ink-faint">
                {t("settings.interests.description")}
              </p>
            </div>
            <div class="flex flex-wrap gap-1.5">
              {#each INTEREST_TAGS as interest (interest)}
                {@const selected = settingsState.interests?.tags.includes(
                  interest,
                ) ?? false}
                <button
                  type="button"
                  aria-pressed={selected}
                  onclick={() => toggleInterest(interest)}
                  class={cn(
                    "rounded-full border px-3 py-1 text-xs transition-colors",
                    selected
                      ? "border-brand bg-brand-soft text-brand"
                      : "border-line bg-panel-2 text-ink-muted hover:border-line-strong hover:text-ink",
                  )}
                >
                  {t(`settings.interest.${interest}`)}
                </button>
              {/each}
            </div>
          </section>
        {/if}
        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.local.heading")}
          </h2>
          {#each localToggleRows as row (row.key)}
            <div
              class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
            >
              <span class="text-sm text-ink">{t(row.labelKey)}</span>
              {@render toggle(
                localPrefs[row.key],
                () => setLocalPref(row.key, !localPrefs[row.key]),
                t(row.labelKey),
              )}
            </div>
          {/each}
          <div class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2">
            <span class="text-sm text-ink">
              {t("settings.local.translationLanguage")}
            </span>
            <select
              value={localPrefs.translationLanguage}
              aria-label={t("settings.local.translationLanguage")}
              onchange={(event) =>
                setLocalPref("translationLanguage", event.currentTarget.value)}
              class="h-8 rounded-md border border-line bg-panel-2 px-2 text-xs text-ink outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
            >
              {#each LANGUAGE_OPTIONS.filter((option) => option.id) as option (option.id)}
                <option value={option.id}>{t(option.labelKey)}</option>
              {/each}
            </select>
          </div>
          <div class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2">
            <span class="text-sm text-ink">
              {t("settings.local.imageLayout")}
            </span>
            <select
              value={localPrefs.imageLayoutMode}
              aria-label={t("settings.local.imageLayout")}
              onchange={(event) =>
                setLocalPref(
                  "imageLayoutMode",
                  event.currentTarget.value === "horizontal"
                    ? "horizontal"
                    : "grid",
                )}
              class="h-8 rounded-md border border-line bg-panel-2 px-2 text-xs text-ink outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
            >
              <option value="grid">{t("settings.local.imageLayoutGrid")}</option>
              <option value="horizontal">
                {t("settings.local.imageLayoutHorizontal")}
              </option>
            </select>
          </div>
          <div class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2">
            <span class="text-sm text-ink">
              {t("settings.local.defaultPostLanguage")}
            </span>
            <select
              value={localPrefs.defaultPostLanguage}
              aria-label={t("settings.local.defaultPostLanguage")}
              onchange={(event) =>
                setLocalPref("defaultPostLanguage", event.currentTarget.value)}
              class="h-8 rounded-md border border-line bg-panel-2 px-2 text-xs text-ink outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
            >
              {#each LANGUAGE_OPTIONS as option (option.id)}
                <option value={option.id}>{t(option.labelKey)}</option>
              {/each}
            </select>
          </div>
          <div
            class="flex flex-col gap-1.5 rounded-lg border border-line px-3 py-2"
          >
            <span class="text-sm text-ink">
              {t("settings.local.contentLanguages")}
            </span>
            <span class="text-xs leading-relaxed text-ink-faint">
              {t("settings.local.contentLanguagesDescription")}
            </span>
            <div class="flex flex-wrap gap-1.5">
              {#each LANGUAGE_OPTIONS.filter((option) => option.id) as option (option.id)}
                <button
                  type="button"
                  aria-pressed={localPrefs.contentLanguages.includes(option.id)}
                  onclick={() => toggleContentLanguage(option.id)}
                  class={cn(
                    "h-7 rounded-md border px-2 text-xs transition-colors",
                    localPrefs.contentLanguages.includes(option.id)
                      ? "border-brand bg-brand-soft text-brand"
                      : "border-line bg-panel text-ink-muted hover:text-ink",
                  )}
                >
                  {t(option.labelKey)}
                </button>
              {/each}
            </div>
          </div>
        </section>
        <section class="flex flex-col gap-2">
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
            <div class="flex flex-col gap-1">
              {#each localPrefs.localMutedRegexes as pattern (pattern)}
                <div
                  class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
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
        <section class="flex flex-col gap-2">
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
            <div class="flex flex-col gap-1">
              {#each localPrefs.repostMutedActors as actor (actor)}
                <div
                  class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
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
      {:else if settingsUi.tab === "shortcuts"}
        <section class="flex flex-col gap-2">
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
              class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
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
                      {#each keysForBinding(formatRecordedBinding()) as key}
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
                    {#each keysForBinding(bindingFor(item.id)) as key}
                      <kbd class="keycap">{key}</kbd>
                    {/each}
                  </span>
                  <Button
                    variant="outline"
                    size="sm"
                    onclick={() => beginRecording(item.id)}
                    class="h-7 rounded-md border-line px-2 text-xs"
                  >
                    {t("settings.shortcuts.change")}
                  </Button>
                  {#if keybindingsState.overrides[item.id]}
                    <Button
                      variant="ghost"
                      size="sm"
                      onclick={() => resetKeybinding(item.id)}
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
        <section class="flex flex-col gap-2">
          <div
            class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
          >
            <span class="text-xs text-ink-muted">
              {t("settings.account.handle")}
            </span>
            <span class="truncate text-sm text-ink">
              @{auth.account?.handle ?? ""}
            </span>
          </div>
          <div
            class="flex flex-col gap-1 rounded-lg border border-line px-3 py-2"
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
          <section class="flex flex-col gap-2">
            <h2 class="text-xs font-medium text-ink-muted">
              {t("settings.account.email")}
            </h2>
            {#if settingsState.accountEmail.email}
              <div
                class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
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

        <section class="flex flex-col gap-2">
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

        <section class="flex flex-col gap-2">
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

        <section class="flex flex-col gap-2">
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

        <section class="flex flex-col gap-2">
          <h2 class="text-xs font-medium text-ink-muted">
            {t("settings.account.appPasswords")}
          </h2>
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
              <div class="flex flex-col gap-1">
                {#each settingsState.appPasswords as password (password.name)}
                  <div
                    class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2"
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
