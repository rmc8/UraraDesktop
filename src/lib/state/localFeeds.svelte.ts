import {
  newLocalFeedId,
  parseLocalFeeds,
  serializeLocalFeeds,
  type LocalFeed,
} from "$lib/domain/localFeeds";
import type { QuickFilterId } from "$lib/domain/quickFilter";
import {
  applyQuickFilterPreset,
  clearQuickFilters,
  quickFilterState,
} from "$lib/state/quickFilter.svelte";

const STORAGE_KEY = "urara-desktop.localFeeds";

function readFeeds(): LocalFeed[] {
  try {
    return parseLocalFeeds(localStorage.getItem(STORAGE_KEY));
  } catch {
    return [];
  }
}

function persist(): void {
  try {
    localStorage.setItem(
      STORAGE_KEY,
      serializeLocalFeeds(localFeedsState.items),
    );
  } catch {
    // storage may be unavailable in private contexts
  }
}

export const localFeedsState = $state<{ items: LocalFeed[] }>({
  items: readFeeds(),
});

export const localFeedUi = $state<{ open: boolean }>({ open: false });

export function openLocalFeedBuilder(): void {
  localFeedUi.open = true;
}

export function closeLocalFeedBuilder(): void {
  localFeedUi.open = false;
}

export function createLocalFeed(
  name: string,
  filters: QuickFilterId[],
): LocalFeed | null {
  const trimmed = name.trim();
  if (!trimmed) return null;
  const feed: LocalFeed = {
    id: newLocalFeedId(),
    name: trimmed.slice(0, 60),
    filters: [...filters],
  };
  localFeedsState.items = [...localFeedsState.items, feed];
  persist();
  return feed;
}

export function removeLocalFeed(id: string): void {
  localFeedsState.items = localFeedsState.items.filter((feed) => feed.id !== id);
  if (quickFilterState.activeLocalFeedId === id) clearQuickFilters();
  persist();
}

export function applyLocalFeed(id: string): void {
  const feed = localFeedsState.items.find((item) => item.id === id);
  if (!feed) return;
  applyQuickFilterPreset(feed.id, feed.filters);
}
