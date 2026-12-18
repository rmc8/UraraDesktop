import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type { UnlistenFn } from "@tauri-apps/api/event";

export function showDesktopNotification(input: {
  id: number;
  title: string;
  body: string;
  target: "notifications" | "messages";
}): Promise<void> {
  return invoke("show_desktop_notification", input);
}

export function updateTrayUnread(count: number): Promise<void> {
  return invoke("update_tray_unread", { count });
}

export function listenNotificationOpen(
  handler: (target: string) => void,
): Promise<UnlistenFn> {
  return listen<{ target?: string }>("notification://open", (event) =>
    handler(event.payload?.target ?? "notifications"),
  );
}
