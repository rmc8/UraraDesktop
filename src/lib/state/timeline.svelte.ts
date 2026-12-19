import { getTimelinePage } from "$lib/api/timeline";
import {
  columnTimelineFeed,
  isDeckFeedColumn,
  type DeckColumn,
} from "$lib/domain/deckModel";
import { toAppError } from "$lib/domain/errors";
import { parseFeedEntry, serializeFeedEntry } from "$lib/domain/feedCache";
import type { WirePost } from "$lib/domain/feedWire";
import type { TimelinePost } from "$lib/domain/post";
import {
  applyPending,
  emptyFeedState,
  feedIncludesOwnPost,
  mapPosts,
  prependOptimisticPost,
  queueUnseen,
  removeActorPostsFromState,
  removePostFromState,
  resetFeedState,
  sameFeed,
} from "$lib/domain/timelineFeed";
import type {
  FeedKind,
  FeedState,
  TimelineFeed,
  TimelineStatus,
} from "$lib/domain/timelineFeed";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";

interface FeedSlot {
  feed: TimelineFeed;
  state: FeedState;
  request: number;
  loadingSelection: number | null;
}

interface ColumnFeedConfig {
  feed: TimelineFeed;
  autoRefreshSeconds: number;
}

const IDLE_STATE: FeedState = emptyFeedState();
const columnConfigs = new Map<string, ColumnFeedConfig>();
let cacheDid: string | null = null;

function slotCacheKey(key: string): string {
  return `urara-desktop.feed-cache.${cacheDid ?? "guest"}.${key}`;
}

function persistSlotCache(key: string, state: FeedState): void {
  if (key.startsWith("column:")) return;
  try {
    localStorage.setItem(
      slotCacheKey(key),
      serializeFeedEntry(state.posts, state.cursor),
    );
  } catch {
    // storage may be unavailable in private contexts
  }
}

function readSlotCache(key: string) {
  try {
    return parseFeedEntry(localStorage.getItem(slotCacheKey(key)));
  } catch {
    return null;
  }
}

/** Choose the account whose cached feeds are hydrated and persisted. */
export function setTimelineCacheAccount(did: string | null): void {
  cacheDid = did?.trim() || null;
}

/** Fill idle slots from the last session so posts appear before the network returns. */
function applyCachedSlot(key: string, slot: FeedSlot): void {
  if (slot.state.status !== "idle") return;
  const entry = readSlotCache(key);
  if (!entry) return;
  slot.state.posts = entry.posts;
  slot.state.pending = [];
  slot.state.cursor = entry.cursor;
  slot.state.loadingMore = false;
  slot.state.error = null;
  slot.state.loadMoreError = null;
  slot.state.status = "ready";
}

/** Fill idle slots from the last session so posts appear before the network returns. */
export function hydrateCachedTimelines(): void {
  for (const [key, slot] of Object.entries(slots)) {
    if (key.startsWith("column:")) continue;
    applyCachedSlot(key, slot);
  }
}

const slots = $state<Record<string, FeedSlot>>({
  "feed:following": {
    feed: { kind: "following" },
    state: emptyFeedState(),
    request: 0,
    loadingSelection: null,
  },
  "feed:discover": {
    feed: { kind: "discover" },
    state: emptyFeedState(),
    request: 0,
    loadingSelection: null,
  },
});

function singleKey(feed: FeedKind): string {
  return `feed:${feed}`;
}

function columnKey(id: string): string {
  return `column:${id}`;
}

function slotFor(key: string, feed: TimelineFeed): FeedSlot {
  const existing = slots[key];
  if (existing) {
    if (!sameFeed(existing.feed, feed)) {
      existing.feed = feed;
      existing.request += 1;
      existing.loadingSelection = null;
      resetFeedState(existing.state);
    }
    return existing;
  }
  const slot: FeedSlot = {
    feed,
    state: emptyFeedState(),
    request: 0,
    loadingSelection: null,
  };
  slots[key] = slot;
  return slot;
}

function ensureColumnSlot(id: string): FeedSlot | null {
  const key = columnKey(id);
  const existing = slots[key];
  if (existing) return existing;
  const config = columnConfigs.get(id);
  if (!config) return null;
  return slotFor(key, config.feed);
}

export function syncDeckColumns(columns: readonly DeckColumn[]): void {
  const active = new Set<string>();
  for (const column of columns) {
    if (!isDeckFeedColumn(column)) continue;
    const key = columnKey(column.id);
    active.add(key);
    const feed = columnTimelineFeed(column);
    columnConfigs.set(column.id, {
      feed,
      autoRefreshSeconds:
        column.settings?.autoRefreshSeconds ??
        (column.settings?.autoRefresh === false ? 0 : 20),
    });
    slotFor(key, feed);
  }
  for (const key of Object.keys(slots)) {
    if (key.startsWith("column:") && !active.has(key)) {
      columnConfigs.delete(key.slice("column:".length));
      delete slots[key];
    }
  }
}

export function timelineFor(feed: FeedKind): FeedState {
  return slots[singleKey(feed)].state;
}

export function timelineForColumn(id: string): FeedState {
  return slots[columnKey(id)]?.state ?? IDLE_STATE;
}

function singleFeedKey(feed: TimelineFeed): string {
  return `single:${JSON.stringify(feed)}`;
}

/** Timeline slot for an arbitrary feed opened in the single-column layout. */
export function timelineForSingle(feed: TimelineFeed): FeedState {
  return slots[singleFeedKey(feed)]?.state ?? IDLE_STATE;
}

export function loadSingleFeed(feed: TimelineFeed): Promise<void> {
  const key = singleFeedKey(feed);
  const slot = slotFor(key, feed);
  applyCachedSlot(key, slot);
  return loadSlot(key);
}

export function loadMoreSingleFeed(feed: TimelineFeed): Promise<void> {
  const key = singleFeedKey(feed);
  if (!slots[key]) return Promise.resolve();
  return loadMoreSlot(key);
}

export function applyPendingSingleFeed(feed: TimelineFeed): void {
  const slot = slots[singleFeedKey(feed)];
  if (slot) applyPending(slot.state);
}

async function loadSlot(key: string): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const slot = slots[key];
  if (!slot) return;
  const selection = auth.selection;
  if (
    slot.state.status === "loading" &&
    slot.loadingSelection === selection
  ) {
    return;
  }

  const state = slot.state;
  const token = ++slot.request;
  slot.loadingSelection = selection;
  state.status = "loading";
  state.error = null;
  lastRefresh.set(key, Date.now());

  try {
    const page = await getTimelinePage(slot.feed, null);
    if (
      token !== slot.request ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    state.posts = mapPosts(page.posts);
    state.pending = [];
    state.cursor = page.cursor ?? null;
    state.status = "ready";
    persistSlotCache(key, state);
  } catch (error) {
    if (
      token !== slot.request ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    state.error = toAppError(error, "timeline");
    state.status = "error";
  } finally {
    if (token === slot.request) slot.loadingSelection = null;
  }
}

async function loadMoreSlot(key: string): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const slot = slots[key];
  if (!slot) return;
  const state = slot.state;
  if (state.status !== "ready" || state.loadingMore || !state.cursor) return;

  const selection = auth.selection;
  state.loadingMore = true;
  state.loadMoreError = null;

  try {
    const page = await getTimelinePage(slot.feed, state.cursor);
    if (auth.status !== "ready" || auth.selection !== selection) return;
    const existing = new Set(state.posts.map((post) => post.id));
    const next = mapPosts(
      page.posts.filter((post) => !existing.has(post.id)),
    );
    state.posts = [...state.posts, ...next];
    state.cursor = page.cursor ?? null;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      state.loadMoreError = toAppError(error, "timeline");
    }
  } finally {
    state.loadingMore = false;
  }
}

const refreshing = new Set<string>();

// Fetch the newest page and prepend unseen posts without touching the
// pagination cursor, so older pages loaded below stay intact.
async function refreshSlot(key: string): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const slot = slots[key];
  if (!slot || slot.state.status !== "ready" || refreshing.has(key)) return;
  const selection = auth.selection;
  refreshing.add(key);
  lastRefresh.set(key, Date.now());

  try {
    const page = await getTimelinePage(slot.feed, null);
    if (auth.status !== "ready" || auth.selection !== selection) return;
    queueUnseen(slot.state, page.posts);
  } catch {
    // Background refresh; keep the current timeline on transient errors.
  } finally {
    refreshing.delete(key);
  }
}

export function loadTimeline(feed: FeedKind): Promise<void> {
  return loadSlot(singleKey(feed));
}

export function loadMoreTimeline(feed: FeedKind): Promise<void> {
  return loadMoreSlot(singleKey(feed));
}

export function refreshTimeline(feed: FeedKind): Promise<void> {
  return refreshSlot(singleKey(feed));
}

export function loadColumnTimeline(id: string): Promise<void> {
  ensureColumnSlot(id);
  return loadSlot(columnKey(id));
}

export function loadMoreColumnTimeline(id: string): Promise<void> {
  ensureColumnSlot(id);
  return loadMoreSlot(columnKey(id));
}

export function refreshColumnTimeline(id: string): Promise<void> {
  ensureColumnSlot(id);
  return refreshSlot(columnKey(id));
}

/** Merge buffered new posts at the top of a single-layout timeline. */
export function applyPendingTimeline(feed: FeedKind): void {
  applyPending(slots[singleKey(feed)].state);
}

/** Merge buffered new posts at the top of a deck column timeline. */
export function applyPendingColumn(id: string): void {
  const slot = slots[columnKey(id)];
  if (slot) applyPending(slot.state);
}

const lastRefresh = new Map<string, number>();
const SINGLE_REFRESH_INTERVAL_MS = 15_000;

export function refreshAllTimelines(): void {
  for (const key of Object.keys(slots)) {
    if (key.startsWith("column:")) {
      const id = key.slice("column:".length);
      if ((columnConfigs.get(id)?.autoRefreshSeconds ?? 20) <= 0) continue;
    }
    void refreshSlot(key);
  }
}

/** Refresh deck columns whose configured interval has elapsed. */
export function refreshDueColumns(now = Date.now()): void {
  for (const key of Object.keys(slots)) {
    if (!key.startsWith("column:")) continue;
    const id = key.slice("column:".length);
    const config = columnConfigs.get(id);
    if (!config || config.autoRefreshSeconds <= 0) continue;
    const last = lastRefresh.get(key) ?? 0;
    if (now - last < config.autoRefreshSeconds * 1000) continue;
    void refreshSlot(key);
  }
}

/** Refresh only the single-layout timeline slots when they are stale. */
export function refreshSingleTimelines(now = Date.now()): void {
  for (const key of Object.keys(slots)) {
    if (key.startsWith("column:")) continue;
    const last = lastRefresh.get(key) ?? 0;
    if (now - last < SINGLE_REFRESH_INTERVAL_MS) continue;
    void refreshSlot(key);
  }
}

/** Periodic refresh used by the page timer: singles plus due columns. */
export function refreshAutomatedTimelines(): void {
  refreshSingleTimelines();
  refreshDueColumns();
}

export function loadColumnTimelinesIfIdle(
  columns: readonly DeckColumn[],
): void {
  for (const column of columns) {
    if (!isDeckFeedColumn(column)) continue;
    const state = timelineForColumn(column.id);
    if (state.status === "idle") {
      void loadColumnTimeline(column.id);
    }
  }
}

function matchesStreamFeed(feed: TimelineFeed, payloadFeed?: string): boolean {
  if (payloadFeed === "discover") return feed.kind === "discover";
  return feed.kind === "following";
}

/** Apply a stream batch to compatible loaded timeline slots. */
export function ingestTimelinePosts(
  payloadFeed: string | undefined,
  posts: WirePost[],
): void {
  for (const [key, slot] of Object.entries(slots)) {
    if (!matchesStreamFeed(slot.feed, payloadFeed)) continue;
    if (slot.state.status !== "ready") continue;
    if (key.startsWith("column:")) {
      const config = columnConfigs.get(key.slice("column:".length));
      if (!config || config.autoRefreshSeconds !== -1) continue;
    }
    queueUnseen(slot.state, posts);
  }
}

/**
 * Prepend a freshly published post into compatible loaded timelines so it
 * appears immediately, before the background refresh returns.
 */
export function insertOptimisticPost(post: TimelinePost): void {
  for (const slot of Object.values(slots)) {
    if (slot.state.status !== "ready") continue;
    if (!feedIncludesOwnPost(slot.feed, post)) continue;
    prependOptimisticPost(slot.state, post);
  }
}

/** Remove a post from the bookmarks feed slots after unbookmarking. */
export function removePostFromBookmarks(uri: string): void {
  for (const slot of Object.values(slots)) {
    if (slot.feed.kind !== "bookmarks") continue;
    removePostFromState(slot.state, uri);
  }
}

/** Remove every post by an actor from loaded timelines (after blocking). */
export function removeActorFromTimelines(did: string): void {
  for (const slot of Object.values(slots)) {
    removeActorPostsFromState(slot.state, did);
  }
}

/** Remove a deleted post from every loaded timeline slot. */
export function removePostFromTimelines(uri: string): void {
  for (const slot of Object.values(slots)) {
    removePostFromState(slot.state, uri);
  }
}

/** Patch a post across every loaded timeline slot (e.g. after editing). */
export function updatePostInTimelines(
  uri: string,
  patch: Partial<TimelinePost>,
): void {
  for (const slot of Object.values(slots)) {
    if (slot.state.posts.some((post) => post.id === uri)) {
      slot.state.posts = slot.state.posts.map((post) =>
        post.id === uri ? { ...post, ...patch } : post,
      );
    }
    if (slot.state.pending.some((post) => post.id === uri)) {
      slot.state.pending = slot.state.pending.map((post) =>
        post.id === uri ? { ...post, ...patch } : post,
      );
    }
  }
}

export function clearTimeline(): void {
  refreshing.clear();
  lastRefresh.clear();
  for (const slot of Object.values(slots)) {
    slot.request += 1;
    slot.loadingSelection = null;
    resetFeedState(slot.state);
  }
}

/** Drop cached feed pages and reset loaded timeline slots to idle. */
export function clearFeedCache(): void {
  clearTimeline();
  try {
    const keys: string[] = [];
    for (let index = 0; index < localStorage.length; index += 1) {
      const key = localStorage.key(index);
      if (key?.startsWith("urara-desktop.feed-cache.")) keys.push(key);
    }
    for (const key of keys) localStorage.removeItem(key);
  } catch {
    // storage may be unavailable in private contexts
  }
}
