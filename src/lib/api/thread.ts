import { invoke } from "@tauri-apps/api/core";
import type { WireThreadView } from "$lib/domain/threadModel";

export function getPostThread(uri: string): Promise<WireThreadView> {
  return invoke<WireThreadView>("get_post_thread", { uri });
}
