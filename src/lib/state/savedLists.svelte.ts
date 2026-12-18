import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";

export interface SavedListSummary {
  uri: string;
  name: string;
  avatar?: string | null;
  description?: string | null;
  creatorHandle?: string | null;
}

export const savedLists = $state<{
  items: SavedListSummary[];
  loading: boolean;
  loaded: boolean;
  error: AppError | null;
}>({
  items: [],
  loading: false,
  loaded: false,
  error: null,
});

export async function loadSavedLists(force = false): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (savedLists.loading) return;
  if (savedLists.loaded && !force) return;

  const selection = auth.selection;
  savedLists.loading = true;
  savedLists.error = null;

  try {
    const items = await invoke<SavedListSummary[]>("list_saved_lists");
    if (auth.selection !== selection) return;
    savedLists.items = items;
    savedLists.loaded = true;
  } catch (error) {
    if (auth.selection === selection) {
      savedLists.error = toAppError(error, "lists");
    }
  } finally {
    savedLists.loading = false;
  }
}

export function clearSavedLists(): void {
  savedLists.items = [];
  savedLists.loaded = false;
  savedLists.loading = false;
  savedLists.error = null;
}
