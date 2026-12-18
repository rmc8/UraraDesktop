import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";

export interface SavedFeedSummary {
  uri: string;
  title: string;
  avatar?: string | null;
  description?: string | null;
  creatorHandle?: string | null;
}

export const savedFeeds = $state<{
  items: SavedFeedSummary[];
  loading: boolean;
  loaded: boolean;
  error: AppError | null;
}>({
  items: [],
  loading: false,
  loaded: false,
  error: null,
});

export async function loadSavedFeeds(force = false): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (savedFeeds.loading) return;
  if (savedFeeds.loaded && !force) return;

  const selection = auth.selection;
  savedFeeds.loading = true;
  savedFeeds.error = null;

  try {
    const items = await invoke<SavedFeedSummary[]>("list_saved_feeds");
    if (auth.selection !== selection) return;
    savedFeeds.items = items;
    savedFeeds.loaded = true;
  } catch (error) {
    if (auth.selection === selection) {
      savedFeeds.error = toAppError(error, "feeds");
    }
  } finally {
    savedFeeds.loading = false;
  }
}

export function clearSavedFeeds(): void {
  savedFeeds.items = [];
  savedFeeds.loaded = false;
  savedFeeds.loading = false;
  savedFeeds.error = null;
}
