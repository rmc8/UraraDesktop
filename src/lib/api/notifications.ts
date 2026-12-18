import { invoke } from "@tauri-apps/api/core";
import type { WireNotificationPage } from "$lib/domain/notificationModel";

export function getNotifications(
  cursor: string | null,
): Promise<WireNotificationPage> {
  return invoke<WireNotificationPage>("get_notifications", { cursor });
}

export function getUnreadCount(): Promise<number> {
  return invoke<number>("get_unread_count");
}

export function updateNotificationsSeen(): Promise<void> {
  return invoke("update_notifications_seen");
}
