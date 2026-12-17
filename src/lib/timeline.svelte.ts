import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { auth, isTauriRuntime } from "$lib/auth.svelte";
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

export interface FeedState {
  status: TimelineStatus;
  posts: TimelinePost[];
  cursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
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

const feedStates = $state<Record<FeedKind, FeedState>>({
  following: emptyFeedState(),
  discover: emptyFeedState(),
});

export function timelineFor(feed: FeedKind): FeedState {
  return feedStates[feed];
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

export async function loadTimeline(feed: FeedKind): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const state = feedStates[feed];
  if (state.status === "loading") return;

  state.status = "loading";
  state.error = null;

  try {
    const page = await invoke<WireTimelinePage>("get_timeline", {
      feed,
      cursor: null,
    });
    if (auth.status !== "ready") return;
    state.posts = page.posts.map(mapPost);
    state.cursor = page.cursor ?? null;
    state.status = "ready";
  } catch (error) {
    if (auth.status !== "ready") return;
    state.error = toAppError(error, "timeline");
    state.status = "error";
  }
}

export async function loadMoreTimeline(feed: FeedKind): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const state = feedStates[feed];
  if (state.status !== "ready" || state.loadingMore || !state.cursor) return;

  state.loadingMore = true;
  state.loadMoreError = null;

  try {
    const page = await invoke<WireTimelinePage>("get_timeline", {
      feed,
      cursor: state.cursor,
    });
    if (auth.status !== "ready") return;
    const existing = new Set(state.posts.map((post) => post.id));
    const next = page.posts.map(mapPost).filter((post) => !existing.has(post.id));
    state.posts = [...state.posts, ...next];
    state.cursor = page.cursor ?? null;
  } catch (error) {
    if (auth.status === "ready") {
      state.loadMoreError = toAppError(error, "timeline");
    }
  } finally {
    state.loadingMore = false;
  }
}

const refreshing = new Set<FeedKind>();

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
export async function refreshTimeline(feed: FeedKind): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const state = feedStates[feed];
  if (state.status !== "ready" || refreshing.has(feed)) return;
  refreshing.add(feed);

  try {
    const page = await invoke<WireTimelinePage>("get_timeline", {
      feed,
      cursor: null,
    });
    if (auth.status !== "ready") return;
    prependUnseen(state, page.posts);
  } catch {
    // Background refresh; keep the current timeline on transient errors.
  } finally {
    refreshing.delete(feed);
  }
}

let streamListener: UnlistenFn | null = null;
let streamSetup: Promise<void> | null = null;
let streamWanted = false;

export async function startTimelineStream(): Promise<void> {
  if (!isTauriRuntime() || streamSetup) return;
  streamWanted = true;
  streamSetup = (async () => {
    try {
      const unlisten = await listen<WireTimelinePostsEvent>(
        "timeline-new-posts",
        (event) => {
          const feed: FeedKind =
            event.payload.feed === "discover" ? "discover" : "following";
          const state = feedStates[feed];
          if (state.status !== "ready") return;
          prependUnseen(state, event.payload.posts);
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
  for (const state of Object.values(feedStates)) {
    state.status = "idle";
    state.posts = [];
    state.cursor = null;
    state.loadingMore = false;
    state.error = null;
    state.loadMoreError = null;
  }
}
