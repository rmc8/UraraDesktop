import { openUrl as openExternal } from "@tauri-apps/plugin-opener";

export function openUrl(url: string): Promise<void> {
  return openExternal(url);
}
