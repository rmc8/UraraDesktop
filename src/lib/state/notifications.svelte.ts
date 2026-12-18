import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import { mapWireAuthor, type WireAuthor } from "$lib/domain/feedWire";
import type { NotificationFilter } from "$lib/domain/notificationGroups";
import type { PostAuthor } from "$lib/domain/post";

interface WireNotification {
  id: string;
  reason: string;
  author: WireAuthor;
  text: string;
  indexedAt: string;
  isRead: boolean;
  reasonSubject?: string | null;
}

interface WireNotificationPage {
  notifications: WireNotification[];
  cursor?: string | null;
}

export interface NotificationItem {
  id: string;
  reason: string;
  author: PostAuthor;
  text: string;
  indexedAt: string;
  isRead: boolean;
  reasonSubject: string | null;
}

export const notificationUnread = $state<{ count: number }>({ count: 0 });
export const notificationFilter = $state<{ value: NotificationFilter }>({
  value: "all",
});
let markingSeen = false;

export type NotificationsStatus = "idle" | "loading" | "ready" | "error";

export const notificationsState = $state<{
  status: NotificationsStatus;
  items: NotificationItem[];
  cursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
}>({
  status: "idle",
  items: [],
  cursor: null,
  loadingMore: false,
  error: null,
  loadMoreError: null,
});

function mapNotification(item: WireNotification): NotificationItem {
  return {
    id: item.id,
    reason: item.reason,
    author: mapWireAuthor(item.author),
    text: item.text,
    indexedAt: item.indexedAt,
    isRead: item.isRead,
    reasonSubject: item.reasonSubject ?? null,
  };
}

export async function loadNotifications(force = false): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (notificationsState.status === "loading") return;
  if (notificationsState.status === "ready" && !force) return;

  const selection = auth.selection;
  notificationsState.status = "loading";
  notificationsState.error = null;
  notificationsState.loadMoreError = null;

  try {
    const page = await invoke<WireNotificationPage>("get_notifications", {
      cursor: null,
    });
    if (auth.status !== "ready" || auth.selection !== selection) return;
    notificationsState.items = page.notifications.map(mapNotification);
    notificationsState.cursor = page.cursor ?? null;
    notificationsState.status = "ready";
    if (notificationsState.items.some((item) => !item.isRead)) {
      void markNotificationsSeen();
    }
  } catch (error) {
    if (auth.status !== "ready" || auth.selection !== selection) return;
    notificationsState.error = toAppError(error, "notifications");
    notificationsState.status = "error";
  }
}

export async function loadMoreNotifications(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (
    notificationsState.status !== "ready" ||
    notificationsState.loadingMore ||
    !notificationsState.cursor
  ) {
    return;
  }

  const selection = auth.selection;
  notificationsState.loadingMore = true;
  notificationsState.loadMoreError = null;

  try {
    const page = await invoke<WireNotificationPage>("get_notifications", {
      cursor: notificationsState.cursor,
    });
    if (auth.status !== "ready" || auth.selection !== selection) return;
    const existing = new Set(notificationsState.items.map((item) => item.id));
    const next = page.notifications
      .map(mapNotification)
      .filter((item) => !existing.has(item.id));
    notificationsState.items = [...notificationsState.items, ...next];
    notificationsState.cursor = page.cursor ?? null;
    if (next.some((item) => !item.isRead)) {
      void markNotificationsSeen();
    }
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      notificationsState.loadMoreError = toAppError(error, "notifications");
    }
  } finally {
    notificationsState.loadingMore = false;
  }
}

export async function refreshUnreadCount(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const selection = auth.selection;

  try {
    const count = await invoke<number>("get_unread_count");
    if (auth.selection !== selection) return;
    notificationUnread.count = Math.max(0, Math.trunc(count));
  } catch {
    // Background badge update; keep the last known count.
  }
}

export async function markNotificationsSeen(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready" || markingSeen) return;
  if (
    notificationsState.items.every((item) => item.isRead) &&
    notificationUnread.count === 0
  ) {
    return;
  }
  markingSeen = true;
  const selection = auth.selection;

  try {
    await invoke("update_notifications_seen");
    if (auth.selection !== selection) return;
    notificationsState.items = notificationsState.items.map((item) =>
      item.isRead ? item : { ...item, isRead: true },
    );
    notificationUnread.count = 0;
  } catch {
    // Retried on the next notifications load or refresh.
  } finally {
    markingSeen = false;
  }
}

export function clearNotifications(): void {
  markingSeen = false;
  notificationUnread.count = 0;
  notificationFilter.value = "all";
  notificationsState.status = "idle";
  notificationsState.items = [];
  notificationsState.cursor = null;
  notificationsState.loadingMore = false;
  notificationsState.error = null;
  notificationsState.loadMoreError = null;
}
