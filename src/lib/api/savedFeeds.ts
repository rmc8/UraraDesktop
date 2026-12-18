import { invoke } from "@tauri-apps/api/core";
import type {
  SavedFeedPreferenceInput,
  SavedFeedSummary,
} from "$lib/domain/savedModel";

export function listSavedFeeds(): Promise<SavedFeedSummary[]> {
  return invoke<SavedFeedSummary[]>("list_saved_feeds");
}

export function updateSavedFeeds(
  items: SavedFeedPreferenceInput[],
): Promise<SavedFeedSummary[]> {
  return invoke<SavedFeedSummary[]>("update_saved_feeds", { items });
}
