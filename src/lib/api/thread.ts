import { invoke } from "@tauri-apps/api/core";
import type { WireThreadView } from "$lib/domain/threadModel";

export function getPostThread(uri: string): Promise<WireThreadView> {
  return invoke<WireThreadView>("get_post_thread", { uri });
}

export function setThreadMuted(root: string, muted: boolean): Promise<void> {
  return invoke("set_thread_muted", { root, muted });
}
