import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type { UnlistenFn } from "@tauri-apps/api/event";

export type MenuEvent =
  | "menu://compose"
  | "menu://refresh"
  | "menu://shortcuts"
  | "menu://appearance"
  | "menu://settings";

export function listenMenuEvent(
  event: MenuEvent,
  handler: () => void,
): Promise<UnlistenFn> {
  return listen(event, () => handler());
}
