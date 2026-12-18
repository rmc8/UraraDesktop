import type { TimelinePost } from "$lib/domain/post";

export interface CachedFeedEntry {
  posts: TimelinePost[];
  cursor: string | null;
  savedAt: number;
}

export const FEED_CACHE_MAX_AGE_MS = 24 * 60 * 60 * 1000;
export const FEED_CACHE_MAX_POSTS = 40;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isCachedPost(value: unknown): value is TimelinePost {
  if (!isRecord(value)) return false;
  if (typeof value.id !== "string" || typeof value.text !== "string") {
    return false;
  }
  if (typeof value.createdAt !== "string") return false;
  const author = value.author;
  if (!isRecord(author)) return false;
  if (
    typeof author.name !== "string" ||
    typeof author.handle !== "string" ||
    typeof author.initial !== "string" ||
    typeof author.tone !== "string"
  ) {
    return false;
  }
  const stats = value.stats;
  if (!isRecord(stats)) return false;
  return (
    typeof stats.replies === "number" &&
    typeof stats.reposts === "number" &&
    typeof stats.likes === "number"
  );
}

/** Serialize the first page of a feed for fast startup display. */
export function serializeFeedEntry(
  posts: readonly TimelinePost[],
  cursor: string | null,
  now = Date.now(),
): string {
  const entry: CachedFeedEntry = {
    posts: posts
      .filter((post) => !post.optimistic)
      .slice(0, FEED_CACHE_MAX_POSTS),
    cursor,
    savedAt: now,
  };
  return JSON.stringify(entry);
}

/** Parse a cached feed entry, dropping malformed or expired data. */
export function parseFeedEntry(
  raw: string | null,
  now = Date.now(),
): CachedFeedEntry | null {
  if (!raw) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!isRecord(parsed)) return null;
    if (typeof parsed.savedAt !== "number") return null;
    const age = now - parsed.savedAt;
    if (!Number.isFinite(age) || age < 0 || age > FEED_CACHE_MAX_AGE_MS) {
      return null;
    }
    if (!Array.isArray(parsed.posts)) return null;
    const posts = parsed.posts.filter(isCachedPost);
    if (posts.length === 0) return null;
    const cursor = typeof parsed.cursor === "string" ? parsed.cursor : null;
    return { posts, cursor, savedAt: parsed.savedAt };
  } catch {
    return null;
  }
}
