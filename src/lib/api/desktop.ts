import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type { UnlistenFn } from "@tauri-apps/api/event";

export type DesktopNotificationTarget =
  | "notifications"
  | "messages"
  | "messages-requests";

export function showDesktopNotification(input: {
  id: number;
  title: string;
  body: string;
  target: DesktopNotificationTarget;
}): Promise<void> {
  return invoke("show_desktop_notification", input);
}

export function updateTrayUnread(count: number, tooltip: string): Promise<void> {
  return invoke("update_tray_unread", { count, tooltip });
}

export function listenNotificationOpen(
  handler: (target: string) => void,
): Promise<UnlistenFn> {
  return listen<{ target?: string }>("notification://open", (event) =>
    handler(event.payload?.target ?? "notifications"),
  );
}
