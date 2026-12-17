import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { auth, isTauriRuntime } from "$lib/auth.svelte";
import type { DeckColumn } from "$lib/deck.svelte";
import { toAppError, type AppError } from "$lib/errors";
import {
  initialFor,
  toneFor,
  type PostAuthor,
  type PostEmbed,
  type TimelinePost,
} from "$lib/post";

interface WireAuthor {
  did: string;
  displayName?: string | null;
  handle: string;
  avatar?: string | null;
}

interface WirePost {
  id: string;
  author: WireAuthor;
  createdAt: string;
  text: string;
  embed?: PostEmbed | null;
  stats: { replies: number; reposts: number; likes: number };
  liked: boolean;
  reposted: boolean;
  bookmarked: boolean;
}

interface WireTimelinePage {
  posts: WirePost[];
  cursor?: string | null;
}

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
  | { kind: "feed"; uri: string };

export interface FeedState {
  status: TimelineStatus;
  posts: TimelinePost[];
  cursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
}

interface FeedSlot {
  feed: TimelineFeed;
  state: FeedState;
}

function emptyFeedState(): FeedState {
  return {
    status: "idle",
    posts: [],
    cursor: null,
    loadingMore: false,
    error: null,
    loadMoreError: null,
  };
}

const IDLE_STATE: FeedState = emptyFeedState();

function sameFeed(a: TimelineFeed, b: TimelineFeed): boolean {
  if (a.kind !== b.kind) return false;
  if (a.kind === "feed" && b.kind === "feed") return a.uri === b.uri;
  return true;
}

const slots = $state<Record<string, FeedSlot>>({
  "feed:following": {
    feed: { kind: "following" },
    state: emptyFeedState(),
  },
  "feed:discover": {
    feed: { kind: "discover" },
    state: emptyFeedState(),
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
      existing.state = emptyFeedState();
    }
    return existing;
  }
  const slot: FeedSlot = { feed, state: emptyFeedState() };
  slots[key] = slot;
  return slot;
}

export function columnTimelineFeed(column: DeckColumn): TimelineFeed {
  switch (column.kind) {
    case "following":
      return { kind: "following" };
    case "discover":
      return { kind: "discover" };
    case "bookmarks":
      return { kind: "bookmarks" };
    case "feed":
      return { kind: "feed", uri: column.target ?? "" };
  }
}

export function syncDeckColumns(columns: readonly DeckColumn[]): void {
  const active = new Set<string>();
  for (const column of columns) {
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

function mapAuthor(author: WireAuthor): PostAuthor {
  const name = author.displayName?.trim() || author.handle;
  return {
    did: author.did,
    name,
    handle: author.handle,
    avatar: author.avatar,
    initial: initialFor(name),
    tone: toneFor(author.did),
  };
}

function mapPost(post: WirePost): TimelinePost {
  return {
    id: post.id,
    author: mapAuthor(post.author),
    createdAt: post.createdAt,
    text: post.text,
    embed: post.embed,
    stats: post.stats,
    liked: post.liked,
    reposted: post.reposted,
    bookmarked: post.bookmarked,
  };
}

async function loadSlot(key: string): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const slot = slots[key];
  if (!slot || slot.state.status === "loading") return;

  const selection = auth.selection;
  const state = slot.state;
  state.status = "loading";
  state.error = null;

  try {
    const page = await invoke<WireTimelinePage>("get_timeline", {
      feed: slot.feed,
      cursor: null,
    });
    if (auth.status !== "ready" || auth.selection !== selection) return;
    state.posts = page.posts.map(mapPost);
    state.cursor = page.cursor ?? null;
    state.status = "ready";
  } catch (error) {
    if (auth.status !== "ready" || auth.selection !== selection) return;
    state.error = toAppError(error, "timeline");
    state.status = "error";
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
    const next = page.posts
      .map(mapPost)
      .filter((post) => !existing.has(post.id));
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

function prependUnseen(state: FeedState, wirePosts: WirePost[]): void {
  const seen = new Set(state.posts.map((post) => post.id));
  const fresh: TimelinePost[] = [];
  for (const post of wirePosts) {
    const mapped = mapPost(post);
    if (seen.has(mapped.id)) continue;
    seen.add(mapped.id);
    fresh.push(mapped);
  }
  if (fresh.length > 0) {
    state.posts = [...fresh, ...state.posts];
  }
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
    prependUnseen(slot.state, page.posts);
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
  return loadSlot(columnKey(id));
}

export function loadMoreColumnTimeline(id: string): Promise<void> {
  return loadMoreSlot(columnKey(id));
}

export function refreshColumnTimeline(id: string): Promise<void> {
  return refreshSlot(columnKey(id));
}

export function refreshAllTimelines(): void {
  for (const key of Object.keys(slots)) {
    void refreshSlot(key);
  }
}

export function loadColumnTimelinesIfIdle(
  columns: readonly DeckColumn[],
): void {
  for (const column of columns) {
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
            prependUnseen(slot.state, event.payload.posts);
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

export function clearTimeline(): void {
  refreshing.clear();
  for (const slot of Object.values(slots)) {
    slot.state = emptyFeedState();
  }
}
