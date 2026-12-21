import * as api from "$lib/api/settings";
import { getAuthKind, type AuthKind } from "$lib/api/auth";
import { toAppError } from "$lib/domain/errors";
import type {
  AccountEmailInfo,
  AppNotificationPrefs,
  AppPasswordSummary,
  ChatNotificationPrefName,
  ChatNotificationPrefs,
  ChatSettings,
  ContentSettings,
  CreatedAppPassword,
  DisplaySettings,
  FeedViewSettings,
  InterestsSettings,
  MutedWord,
  NotificationPrefName,
  PostInteractionSettings,
  VerificationSettings,
} from "$lib/domain/settingsModel";
import type { ReplyRestriction } from "$lib/domain/composeModel";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { errorText } from "$lib/state/errorText";

export type SettingsTab =
  | "notifications"
  | "chat"
  | "post"
  | "appearance"
  | "muted"
  | "display"
  | "content"
  | "moderation"
  | "shortcuts"
  | "account";

export const settingsUi = $state<{ open: boolean; tab: SettingsTab }>({
  open: false,
  tab: "notifications",
});

export function openSettings(tab: SettingsTab = "notifications"): void {
  settingsUi.tab = tab;
  settingsUi.open = true;
}

export const settingsState = $state<{
  loaded: boolean;
  loading: boolean;
  pending: string | null;
  notificationPrefs: AppNotificationPrefs | null;
  chat: ChatSettings | null;
  chatNotifications: ChatNotificationPrefs | null;
  postInteraction: PostInteractionSettings | null;
  mutedWords: MutedWord[] | null;
  display: DisplaySettings | null;
  content: ContentSettings | null;
  interests: InterestsSettings | null;
  verification: VerificationSettings | null;
  hiddenPosts: string[] | null;
  accountEmail: AccountEmailInfo | null;
  appPasswords: AppPasswordSummary[] | null;
  authKind: AuthKind | null;
  errors: Partial<Record<SettingsTab, string>>;
}>({
  loaded: false,
  loading: false,
  pending: null,
  notificationPrefs: null,
  chat: null,
  chatNotifications: null,
  postInteraction: null,
  mutedWords: null,
  display: null,
  content: null,
  interests: null,
  verification: null,
  hiddenPosts: null,
  accountEmail: null,
  appPasswords: null,
  authKind: null,
  errors: {},
});

function formatError(error: unknown, key: string): string {
  return errorText(key, toAppError(error, "settings"));
}

export function clearSettings(): void {
  settingsState.loaded = false;
  settingsState.loading = false;
  settingsState.pending = null;
  settingsState.notificationPrefs = null;
  settingsState.chat = null;
  settingsState.chatNotifications = null;
  settingsState.postInteraction = null;
  settingsState.mutedWords = null;
  settingsState.display = null;
  settingsState.content = null;
  settingsState.interests = null;
  settingsState.verification = null;
  settingsState.hiddenPosts = null;
  settingsState.accountEmail = null;
  settingsState.appPasswords = null;
  settingsState.authKind = null;
  settingsState.errors = {};
}

export async function loadSettings(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const selection = auth.selection;
  settingsState.loading = true;
  settingsState.errors = {};
  const authKind = await getAuthKind().catch(() => null);
  if (auth.status !== "ready" || auth.selection !== selection) return;
  settingsState.authKind = authKind;
  const results = await Promise.allSettled([
    api.getNotificationPrefs(),
    api.getChatSettings(),
    api.getChatNotificationPrefs(),
    api.getMutedWords(),
    api.getDisplaySettings(),
    api.getContentSettings(),
    api.getInterestsSettings(),
    api.getVerificationSettings(),
    authKind === "password" ? api.listAppPasswords() : Promise.resolve(null),
    api.getHiddenPosts(),
    api.getPostInteractionPrefs(),
    api.getAccountEmailInfo(),
  ]);
  if (auth.status !== "ready" || auth.selection !== selection) return;
  const [
    notif,
    chat,
    chatNotifications,
    muted,
    display,
    content,
    interests,
    verification,
    passwords,
    hidden,
    post,
    emailInfo,
  ] = results;
  if (notif.status === "fulfilled") settingsState.notificationPrefs = notif.value;
  else
    settingsState.errors.notifications = formatError(
      notif.reason,
      "settings.loadError",
    );
  if (chat.status === "fulfilled") settingsState.chat = chat.value;
  else settingsState.errors.chat = formatError(chat.reason, "settings.loadError");
  if (chatNotifications.status === "fulfilled")
    settingsState.chatNotifications = chatNotifications.value;
  else if (!settingsState.errors.chat)
    settingsState.errors.chat = formatError(
      chatNotifications.reason,
      "settings.loadError",
    );
  if (muted.status === "fulfilled") settingsState.mutedWords = muted.value;
  else settingsState.errors.muted = formatError(muted.reason, "settings.loadError");
  if (display.status === "fulfilled") settingsState.display = display.value;
  else
    settingsState.errors.display = formatError(
      display.reason,
      "settings.loadError",
    );
  if (content.status === "fulfilled") settingsState.content = content.value;
  else
    settingsState.errors.content = formatError(
      content.reason,
      "settings.loadError",
    );
  if (interests.status === "fulfilled")
    settingsState.interests = interests.value;
  if (verification.status === "fulfilled")
    settingsState.verification = verification.value;
  if (passwords.status === "fulfilled") {
    settingsState.appPasswords = passwords.value;
  } else if (settingsState.authKind === "password") {
    settingsState.errors.account = formatError(
      passwords.reason,
      "settings.loadError",
    );
  }
  if (hidden.status === "fulfilled") settingsState.hiddenPosts = hidden.value;
  if (post.status === "fulfilled") settingsState.postInteraction = post.value;
  else
    settingsState.errors.post = formatError(post.reason, "settings.loadError");
  if (emailInfo.status === "fulfilled")
    settingsState.accountEmail = emailInfo.value;
  settingsState.loaded = true;
  settingsState.loading = false;
}

export async function restoreHiddenPost(uri: string): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  settingsState.hiddenPosts = await api.unhidePost(uri);
}

/** Background load for local post filters (muted words, labels, hidden posts). */
export async function loadFilterSettings(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const selection = auth.selection;
  const [muted, content, hidden, post, verification, display] =
    await Promise.allSettled([
      api.getMutedWords(),
      api.getContentSettings(),
      api.getHiddenPosts(),
      api.getPostInteractionPrefs(),
      api.getVerificationSettings(),
      api.getDisplaySettings(),
    ]);
  if (auth.status !== "ready" || auth.selection !== selection) return;
  if (muted.status === "fulfilled") settingsState.mutedWords = muted.value;
  if (content.status === "fulfilled") settingsState.content = content.value;
  if (hidden.status === "fulfilled") settingsState.hiddenPosts = hidden.value;
  if (post.status === "fulfilled") settingsState.postInteraction = post.value;
  if (verification.status === "fulfilled")
    settingsState.verification = verification.value;
  if (display.status === "fulfilled")
    settingsState.display = display.value;
}

/** Background load for notification preferences used by desktop notifications. */
export async function loadNotificationPrefs(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const selection = auth.selection;
  try {
    const prefs = await api.getNotificationPrefs();
    if (auth.selection === selection) settingsState.notificationPrefs = prefs;
  } catch {
    // Background sync; the settings dialog reports load errors.
  }
}

async function runAction(
  key: string,
  section: SettingsTab,
  action: () => Promise<void>,
): Promise<boolean> {
  if (settingsState.pending) return false;
  settingsState.pending = key;
  delete settingsState.errors[section];
  try {
    await action();
    return true;
  } catch (error) {
    settingsState.errors[section] = formatError(error, "settings.actionError");
    return false;
  } finally {
    settingsState.pending = null;
  }
}

export function updateNotificationPref(
  name: NotificationPrefName,
  patch: Partial<{
    include: "all" | "follows";
    list: boolean;
    push: boolean;
  }>,
): Promise<boolean> {
  return runAction(`notification:${name}`, "notifications", async () => {
    const current = settingsState.notificationPrefs?.[name];
    if (!current) return;
    const next = { ...current, ...patch };
    settingsState.notificationPrefs = await api.updateNotificationPref({
      name,
      ...next,
    });
  });
}

export function saveInterests(tags: string[]): Promise<boolean> {
  return runAction("interests", "content", async () => {
    settingsState.interests = await api.updateInterestsSettings(tags);
  });
}

export function setHideVerificationBadges(
  hideBadges: boolean,
): Promise<boolean> {
  return runAction("verification", "content", async () => {
    settingsState.verification = await api.updateVerificationSettings(hideBadges);
  });
}

export function setChatSettings(patch: Partial<ChatSettings>): Promise<boolean> {
  return runAction("chat", "chat", async () => {
    const current = settingsState.chat;
    if (!current) return;
    const next = { ...current, ...patch };
    settingsState.chat = await api.setChatSettings(
      next.allowIncoming,
      next.allowGroupInvites,
    );
  });
}

export function updateChatNotificationPref(
  name: ChatNotificationPrefName,
  patch: Partial<ChatNotificationPrefs[ChatNotificationPrefName]>,
): Promise<boolean> {
  return runAction(`chatNotification:${name}`, "chat", async () => {
    const current = settingsState.chatNotifications?.[name];
    if (!current) return;
    const next = { ...current, ...patch };
    settingsState.chatNotifications = await api.updateChatNotificationPref({
      name,
      ...next,
    });
  });
}

export function addMutedWord(value: string): Promise<boolean> {
  return runAction("muted:add", "muted", async () => {
    settingsState.mutedWords = await api.addMutedWord(value);
  });
}

export function removeMutedWord(word: MutedWord): Promise<boolean> {
  return runAction(`muted:${word.id || word.value}`, "muted", async () => {
    settingsState.mutedWords = await api.removeMutedWord(word.id || word.value);
  });
}

export function setPostInteractionReplyRestriction(
  replyRestriction: ReplyRestriction,
): Promise<boolean> {
  return runAction("post:reply", "post", async () => {
    settingsState.postInteraction =
      await api.updatePostInteractionPrefs(replyRestriction);
  });
}

export function updateFeedViewPref(
  patch: Partial<FeedViewSettings>,
): Promise<boolean> {
  return runAction("display:feed", "display", async () => {
    const current = settingsState.display?.feedView;
    if (!current) return;
    const next = { ...current, ...patch };
    settingsState.display = await api.updateFeedViewPrefs(next);
  });
}

export function setThreadSort(sort: string): Promise<boolean> {
  return runAction("display:thread", "display", async () => {
    settingsState.display = await api.updateThreadViewPrefs(sort);
  });
}

export function setAdultContentEnabled(enabled: boolean): Promise<boolean> {
  return runAction("content:adult", "content", async () => {
    settingsState.content = await api.updateAdultContentPref(enabled);
  });
}

export function setContentLabelVisibility(
  label: string,
  visibility: string,
): Promise<boolean> {
  return runAction(`content:${label}`, "content", async () => {
    settingsState.content = await api.updateContentLabelPref(label, visibility);
  });
}

export function setEmailAuthFactor(enabled: boolean): Promise<boolean> {
  return runAction("account:email2fa", "account", async () => {
    const email = settingsState.accountEmail?.email;
    if (!email) return;
    settingsState.accountEmail = await api.updateEmailAuthFactor(email, enabled);
  });
}

export function revokeAppPassword(name: string): Promise<boolean> {
  return runAction(`appPassword:${name}`, "account", async () => {
    settingsState.appPasswords = await api.revokeAppPassword(name);
  });
}

export async function createAppPassword(
  name: string,
): Promise<CreatedAppPassword | null> {
  if (settingsState.pending) return null;
  settingsState.pending = "appPassword:create";
  delete settingsState.errors.account;
  try {
    const created = await api.createAppPassword(name);
    settingsState.appPasswords = await api.listAppPasswords();
    return created;
  } catch (error) {
    settingsState.errors.account = formatError(error, "settings.actionError");
    return null;
  } finally {
    settingsState.pending = null;
  }
}
