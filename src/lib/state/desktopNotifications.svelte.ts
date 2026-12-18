import {
  listenNotificationOpen,
  showDesktopNotification,
  type DesktopNotificationTarget,
  type UnlistenFn,
} from "$lib/api/desktop";
import { getNotifications } from "$lib/api/notifications";
import { normalizeNotificationReason } from "$lib/domain/notificationGroups";
import type { WireNotification } from "$lib/domain/notificationModel";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { t } from "$lib/state/i18n.svelte";
import { openThreadView, selectView } from "$lib/state/navigation.svelte";
import { selectMessagesTab } from "$lib/state/messagesUi.svelte";
import { settingsState } from "$lib/state/settings.svelte";

const STORAGE_KEY = "urara-desktop.desktopNotifications";
const KNOWN_REASONS = new Set([
  "like",
  "repost",
  "follow",
  "mention",
  "reply",
  "quote",
]);

function readEnabled(): boolean {
  try {
    return localStorage.getItem(STORAGE_KEY) !== "off";
  } catch {
    return true;
  }
}

export const desktopNotifications = $state<{ enabled: boolean }>({
  enabled: readEnabled(),
});

export function setDesktopNotificationsEnabled(enabled: boolean): void {
  desktopNotifications.enabled = enabled;
  try {
    localStorage.setItem(STORAGE_KEY, enabled ? "on" : "off");
  } catch {
    // storage may be unavailable in private contexts
  }
}

let seenIds = new Set<string>();
let seeded = false;
let nextNotificationId = 1000;
let lastChat = { accepted: 0, requests: 0 };
let chatSeeded = false;

export function resetDesktopNotifications(): void {
  seenIds = new Set();
  seeded = false;
  lastChat = { accepted: 0, requests: 0 };
  chatSeeded = false;
}

export function resetChatNotificationBaseline(): void {
  lastChat = { accepted: 0, requests: 0 };
  chatSeeded = false;
}

function isAway(): boolean {
  if (typeof document === "undefined") return false;
  return document.visibilityState !== "visible" || !document.hasFocus();
}

function reasonEnabled(reason: string): boolean {
  const prefs = settingsState.notificationPrefs;
  if (!prefs) return true;
  const normalized = normalizeNotificationReason(reason);
  switch (normalized) {
    case "like":
    case "repost":
    case "follow":
    case "mention":
    case "reply":
    case "quote": {
      const pref = prefs[normalized];
      return Boolean(pref?.list || pref?.push);
    }
    default:
      return true;
  }
}

export function notificationBody(item: WireNotification): string {
  const normalized = normalizeNotificationReason(item.reason);
  const reason = KNOWN_REASONS.has(normalized) ? normalized : "other";
  const name = item.author.displayName?.trim() || item.author.handle;
  const line = t(`notifications.reason.${reason}`, { name });
  const text = item.text.trim();
  if (!text) return line;
  const snippet = text.length > 140 ? `${text.slice(0, 140)}…` : text;
  return `${line}: ${snippet}`;
}

async function notify(
  title: string,
  body: string,
  target: DesktopNotificationTarget,
  subject: string | null = null,
): Promise<void> {
  if (!isTauriRuntime()) return;
  try {
    await showDesktopNotification({
      id: nextNotificationId++,
      title,
      body,
      target,
      subject,
    });
  } catch {
    // Desktop notifications are best-effort.
  }
}

export async function sendTestDesktopNotification(): Promise<void> {
  await notify(
    t("settings.desktop.testTitle"),
    t("settings.desktop.testBody"),
    "notifications",
  );
}

/** Poll recent notifications and surface unseen ones while the app is in the background. */
export async function pollDesktopNotifications(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const selection = auth.selection;
  try {
    const page = await getNotifications(null);
    if (auth.status !== "ready" || auth.selection !== selection) return;
    if (!seeded) {
      for (const item of page.notifications) seenIds.add(item.id);
      seeded = true;
      return;
    }
    const fresh = page.notifications.filter((item) => !seenIds.has(item.id));
    for (const item of fresh) seenIds.add(item.id);
    if (fresh.length === 0 || !desktopNotifications.enabled || !isAway()) {
      return;
    }
    const targets = fresh
      .slice()
      .reverse()
      .filter((item) => reasonEnabled(item.reason))
      .slice(-3);
    for (const item of targets) {
      await notify(
        t("notifications.desktop.activeTitle"),
        notificationBody(item),
        "notifications",
        item.reasonSubject ?? null,
      );
    }
  } catch {
    // Background poll; ignore transient errors.
  }
}

/** React to chat unread count increases. */
export function trackChatUnread(accepted: number, requests: number): void {
  const next = {
    accepted: Math.max(0, Math.trunc(accepted)),
    requests: Math.max(0, Math.trunc(requests)),
  };
  if (!chatSeeded) {
    lastChat = next;
    chatSeeded = true;
    return;
  }
  const previous = lastChat;
  lastChat = next;
  if (!desktopNotifications.enabled || !isAway()) return;
  if (next.requests > previous.requests) {
    void notify(
      t("notifications.desktop.requestTitle"),
      t("notifications.desktop.requestBody"),
      "messages-requests",
    );
  } else if (next.accepted > previous.accepted) {
    void notify(
      t("notifications.desktop.chatTitle"),
      t("notifications.desktop.chatBody"),
      "messages",
    );
  }
}

/** Navigate when a desktop notification is clicked. */
export function initDesktopNotificationEvents(): () => void {
  if (!isTauriRuntime()) return () => {};
  let disposed = false;
  let unlisten: UnlistenFn | null = null;
  void listenNotificationOpen((target, subject) => {
    if (target === "messages-requests") {
      selectMessagesTab("requests");
      selectView({ kind: "messages" });
    } else if (target === "messages") {
      selectMessagesTab("chats");
      selectView({ kind: "messages" });
    } else if (subject && subject.includes("/app.bsky.feed.post/")) {
      openThreadView(subject);
    } else {
      selectView({ kind: "notifications" });
    }
  })
    .then((fn) => {
      if (disposed) fn();
      else unlisten = fn;
    })
    .catch(() => {
      // Listener registration is best-effort.
    });
  return () => {
    disposed = true;
    unlisten?.();
    unlisten = null;
  };
}
