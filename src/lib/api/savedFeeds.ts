import { invoke } from "@tauri-apps/api/core";
import type { SavedFeedSummary } from "$lib/domain/savedModel";

export function listSavedFeeds(): Promise<SavedFeedSummary[]> {
  return invoke<SavedFeedSummary[]>("list_saved_feeds");
}
