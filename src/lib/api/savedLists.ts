import { invoke } from "@tauri-apps/api/core";
import type { SavedListSummary } from "$lib/domain/savedModel";

export function listSavedLists(): Promise<SavedListSummary[]> {
  return invoke<SavedListSummary[]>("list_saved_lists");
}
