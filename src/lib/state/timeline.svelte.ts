import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import {
  deck,
  isDeckFeedColumn,
  type DeckColumn,
  type DeckFeedColumn,
} from "$lib/state/deck.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import {
  mapWirePost,
  type WirePost,
  type WireTimelinePage,
} from "$lib/domain/feedWire";
import type { TimelinePost } from "$lib/domain/post";

interface WireTimelinePostsEvent {
  feed?: string;
  posts: WirePost[];
}

export type TimelineStatus = "idle" | "loading" | "ready" | "error";
export type FeedKind = "following" | "discover";

export type TimelineFeed =
  | { kind: "following" }
  | { kind: "discover" }
  | { kind: "bookmarks" }
  | { kind: "likes"; actor?: string }
  | { kind: "media"; actor?: string }
  | { kind: "replies"; actor?: string }
  | { kind: "reposts"; actor?: string }
  | { kind: "feed"; uri: string }
  | { kind: "author"; actor: string }
  | { kind: "list"; uri: string };

export interface FeedState {
  status: TimelineStatus;
  posts: TimelinePost[];
  pending: TimelinePost[];
  cursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
}

interface FeedSlot {
  feed: TimelineFeed;
  state: FeedState;
  request: number;
  loadingSelection: number | null;
}

function emptyFeedState(): FeedState {
  return {
    status: "idle",
    posts: [],
    pending: [],
    cursor: null,
    loadingMore: false,
    error: null,
    loadMoreError: null,
  };
}

function resetFeedState(state: FeedState): void {
  state.status = "idle";
  state.posts = [];
  state.pending = [];
  state.cursor = null;
  state.loadingMore = false;
  state.error = null;
  state.loadMoreError = null;
}

const IDLE_STATE: FeedState = emptyFeedState();

function feedIdentity(feed: TimelineFeed): string {
  switch (feed.kind) {
    case "feed":
      return `feed:${feed.uri}`;
    case "list":
      return `list:${feed.uri}`;
    case "author":
      return `author:${feed.actor}`;
    case "likes":
    case "media":
    case "replies":
    case "reposts":
      return `${feed.kind}:${feed.actor ?? ""}`;
    default:
      return feed.kind;
  }
}

function sameFeed(a: TimelineFeed, b: TimelineFeed): boolean {
  return feedIdentity(a) === feedIdentity(b);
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
  const column = deck.columns.find((item) => item.id === id);
  if (!column || !isDeckFeedColumn(column)) return null;
  return slotFor(key, columnTimelineFeed(column));
}

export function columnTimelineFeed(column: DeckFeedColumn): TimelineFeed {
  switch (column.kind) {
    case "following":
      return { kind: "following" };
    case "discover":
      return { kind: "discover" };
    case "bookmarks":
      return { kind: "bookmarks" };
    case "feed":
      return { kind: "feed", uri: column.target ?? "" };
    case "likes":
      return { kind: "likes" };
    case "media":
      return { kind: "media" };
    case "replies":
      return { kind: "replies" };
    case "reposts":
      return { kind: "reposts" };
    case "author":
      return { kind: "author", actor: column.target ?? "" };
    case "list":
      return { kind: "list", uri: column.target ?? "" };
    case "author-likes":
      return { kind: "likes", actor: column.target ?? "" };
    case "author-media":
      return { kind: "media", actor: column.target ?? "" };
    case "author-replies":
      return { kind: "replies", actor: column.target ?? "" };
    case "author-reposts":
      return { kind: "reposts", actor: column.target ?? "" };
  }
}

export function syncDeckColumns(columns: readonly DeckColumn[]): void {
  const active = new Set<string>();
  for (const column of columns) {
    if (!isDeckFeedColumn(column)) continue;
    const key = columnKey(column.id);
    active.add(key);
    slotFor(key, columnTimelineFeed(column));
  }
  for (const key of Object.keys(slots)) {
    if (key.startsWith("column:") && !active.has(key)) {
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

function mapPost(post: WirePost): TimelinePost {
  return mapWirePost(post);
}

function mapPosts(posts: WirePost[]): TimelinePost[] {
  const seen = new Set<string>();
  const result: TimelinePost[] = [];
  for (const post of posts) {
    const mapped = mapWirePost(post);
    if (seen.has(mapped.id)) continue;
    seen.add(mapped.id);
    result.push(mapped);
  }
  return result;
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

  try {
    const page = await invoke<WireTimelinePage>("get_timeline", {
      feed: slot.feed,
      cursor: null,
    });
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
    const page = await invoke<WireTimelinePage>("get_timeline", {
      feed: slot.feed,
      cursor: state.cursor,
    });
    if (auth.status !== "ready" || auth.selection !== selection) return;
    const existing = new Set(state.posts.map((post) => post.id));
    const next = mapPosts(page.posts).filter(
      (post) => !existing.has(post.id),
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

function queueUnseen(state: FeedState, wirePosts: WirePost[]): void {
  const seen = new Set([
    ...state.posts.map((post) => post.id),
    ...state.pending.map((post) => post.id),
  ]);
  const optimisticIds = new Set(
    state.posts.filter((post) => post.optimistic).map((post) => post.id),
  );
  const replacements = new Map<string, TimelinePost>();
  const fresh: TimelinePost[] = [];
  for (const post of wirePosts) {
    const mapped = mapPost(post);
    if (optimisticIds.has(mapped.id)) {
      if (!replacements.has(mapped.id)) replacements.set(mapped.id, mapped);
      continue;
    }
    if (seen.has(mapped.id)) continue;
    seen.add(mapped.id);
    fresh.push(mapped);
  }
  if (replacements.size > 0) {
    state.posts = state.posts.map(
      (post) => replacements.get(post.id) ?? post,
    );
  }
  if (fresh.length > 0) {
    state.pending = [...fresh, ...state.pending];
  }
}

function applyPending(state: FeedState): void {
  if (state.pending.length === 0) return;
  state.posts = [...state.pending, ...state.posts];
  state.pending = [];
}

// Fetch the newest page and prepend unseen posts without touching the
// pagination cursor, so older pages loaded below stay intact.
async function refreshSlot(key: string): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const slot = slots[key];
  if (!slot || slot.state.status !== "ready" || refreshing.has(key)) return;
  const selection = auth.selection;
  refreshing.add(key);

  try {
    const page = await invoke<WireTimelinePage>("get_timeline", {
      feed: slot.feed,
      cursor: null,
    });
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

export function refreshAllTimelines(): void {
  for (const key of Object.keys(slots)) {
    if (key.startsWith("column:")) {
      const id = key.slice("column:".length);
      const column = deck.columns.find((item) => item.id === id);
      if (column?.settings?.autoRefresh === false) continue;
    }
    void refreshSlot(key);
  }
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

let streamListener: UnlistenFn | null = null;
let streamSetup: Promise<void> | null = null;
let streamWanted = false;

function matchesStreamFeed(feed: TimelineFeed, payloadFeed?: string): boolean {
  if (payloadFeed === "discover") return feed.kind === "discover";
  return feed.kind === "following";
}

export async function startTimelineStream(): Promise<void> {
  if (!isTauriRuntime() || streamSetup) return;
  streamWanted = true;
  streamSetup = (async () => {
    try {
      const unlisten = await listen<WireTimelinePostsEvent>(
        "timeline-new-posts",
        (event) => {
          for (const slot of Object.values(slots)) {
            if (!matchesStreamFeed(slot.feed, event.payload.feed)) continue;
            if (slot.state.status !== "ready") continue;
            queueUnseen(slot.state, event.payload.posts);
          }
        },
      );
      if (!streamWanted) {
        unlisten();
        return;
      }
      streamListener = unlisten;
      await invoke("start_following_stream");
    } catch (error) {
      console.error("Failed to start timeline stream", error);
    }
  })();
  await streamSetup;
}

export async function restartTimelineStream(): Promise<void> {
  await startTimelineStream();
  if (!isTauriRuntime() || !streamListener) return;
  try {
    await invoke("start_following_stream");
  } catch (error) {
    console.error("Failed to restart timeline stream", error);
  }
}

export async function stopTimelineStream(): Promise<void> {
  streamWanted = false;
  const setup = streamSetup;
  streamSetup = null;
  if (setup) await setup;
  streamListener?.();
  streamListener = null;
  if (!isTauriRuntime()) return;
  try {
    await invoke("stop_following_stream");
  } catch (error) {
    console.error("Failed to stop timeline stream", error);
  }
}

function feedIncludesOwnPost(feed: TimelineFeed, post: TimelinePost): boolean {
  const did = post.author.did;
  const handle = post.author.handle.toLowerCase();
  const isOwn = (actor?: string) =>
    Boolean(did && actor === did) || actor?.toLowerCase() === handle;
  switch (feed.kind) {
    case "following":
      return true;
    case "author":
      return isOwn(feed.actor);
    case "replies":
      return Boolean(post.isReply) && isOwn(feed.actor);
    case "media":
      return (
        (post.embed?.kind === "images" || post.embed?.kind === "video") &&
        isOwn(feed.actor)
      );
    default:
      return false;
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
    if (
      slot.state.posts.some((item) => item.id === post.id) ||
      slot.state.pending.some((item) => item.id === post.id)
    ) {
      continue;
    }
    slot.state.posts = [post, ...slot.state.posts];
  }
}

/** Remove every post by an actor from loaded timelines (after blocking). */
export function removeActorFromTimelines(did: string): void {
  for (const slot of Object.values(slots)) {
    if (slot.state.posts.some((post) => post.author.did === did)) {
      slot.state.posts = slot.state.posts.filter(
        (post) => post.author.did !== did,
      );
    }
    if (slot.state.pending.some((post) => post.author.did === did)) {
      slot.state.pending = slot.state.pending.filter(
        (post) => post.author.did !== did,
      );
    }
  }
}

/** Remove a deleted post from every loaded timeline slot. */
export function removePostFromTimelines(uri: string): void {
  for (const slot of Object.values(slots)) {
    if (slot.state.posts.some((post) => post.id === uri)) {
      slot.state.posts = slot.state.posts.filter((post) => post.id !== uri);
    }
    if (slot.state.pending.some((post) => post.id === uri)) {
      slot.state.pending = slot.state.pending.filter((post) => post.id !== uri);
    }
  }
}

export function clearTimeline(): void {
  refreshing.clear();
  for (const slot of Object.values(slots)) {
    slot.request += 1;
    slot.loadingSelection = null;
    resetFeedState(slot.state);
  }
}
