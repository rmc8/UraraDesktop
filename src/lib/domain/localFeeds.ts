import { isQuickFilterId, type QuickFilterId } from "$lib/domain/quickFilter";

export interface LocalFeed {
  id: string;
  name: string;
  filters: QuickFilterId[];
}

const MAX_FEEDS = 50;

export function parseLocalFeeds(raw: string | null): LocalFeed[] {
  if (!raw) return [];
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    const feeds: LocalFeed[] = [];
    const seen = new Set<string>();
    for (const item of parsed) {
      if (!item || typeof item !== "object") continue;
      const data = item as Record<string, unknown>;
      if (typeof data.id !== "string" || !data.id || seen.has(data.id)) continue;
      const name = typeof data.name === "string" ? data.name.trim() : "";
      if (!name) continue;
      const filters: QuickFilterId[] = [];
      if (Array.isArray(data.filters)) {
        for (const value of data.filters) {
          if (typeof value === "string" && isQuickFilterId(value) && !filters.includes(value)) {
            filters.push(value);
          }
        }
      }
      seen.add(data.id);
      feeds.push({ id: data.id, name: name.slice(0, 60), filters });
      if (feeds.length >= MAX_FEEDS) break;
    }
    return feeds;
  } catch {
    return [];
  }
}

export function serializeLocalFeeds(feeds: readonly LocalFeed[]): string {
  return JSON.stringify(feeds);
}

export function newLocalFeedId(): string {
  return `local-feed-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;
}
