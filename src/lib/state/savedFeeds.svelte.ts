import { listSavedFeeds, updateSavedFeeds } from "$lib/api/savedFeeds";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import type { SavedFeedSummary } from "$lib/domain/savedModel";

export type { SavedFeedSummary } from "$lib/domain/savedModel";

export const savedFeeds = $state<{
  items: SavedFeedSummary[];
  loading: boolean;
  loaded: boolean;
  saving: boolean;
  error: AppError | null;
}>({
  items: [],
  loading: false,
  loaded: false,
  saving: false,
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
    const items = await listSavedFeeds();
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

export async function saveSavedFeedOrder(
  items: SavedFeedSummary[],
): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready" || savedFeeds.saving) {
    return false;
  }
  const selection = auth.selection;
  const previous = savedFeeds.items;
  savedFeeds.items = items;
  savedFeeds.saving = true;
  savedFeeds.error = null;
  try {
    const updated = await updateSavedFeeds(
      items.map((item) => ({
        id: item.id,
        value: item.uri,
        pinned: item.pinned,
      })),
    );
    if (auth.selection !== selection) return false;
    savedFeeds.items = updated;
    return true;
  } catch (error) {
    if (auth.selection === selection) {
      savedFeeds.items = previous;
      savedFeeds.error = toAppError(error, "feeds");
    }
    return false;
  } finally {
    savedFeeds.saving = false;
  }
}

export function clearSavedFeeds(): void {
  savedFeeds.items = [];
  savedFeeds.loaded = false;
  savedFeeds.loading = false;
  savedFeeds.saving = false;
  savedFeeds.error = null;
}
