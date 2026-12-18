import type { AppError } from "$lib/domain/errors";
import { mapWirePost, type WirePost } from "$lib/domain/feedWire";
import type { TimelinePost } from "$lib/domain/post";

export type TimelineStatus = "idle" | "loading" | "ready" | "error";
export type FeedKind = "following" | "discover";

export type TimelineFeed =
  | { kind: "following" }
  | { kind: "discover" }
  | { kind: "bookmarks" }
  | { kind: "likes"; actor?: string }
  | { kind: "media"; actor?: string }
  | { kind: "video"; actor?: string }
  | { kind: "replies"; actor?: string }
  | { kind: "reposts"; actor?: string }
  | { kind: "feed"; uri: string }
  | { kind: "author"; actor: string }
  | { kind: "list"; uri: string };

export interface ExploreFeedSummary {
  uri: string;
  title: string;
  description?: string;
  avatar?: string;
  creatorHandle?: string;
}

export interface FeedState {
  status: TimelineStatus;
  posts: TimelinePost[];
  pending: TimelinePost[];
  cursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
}

export function emptyFeedState(): FeedState {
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

export function resetFeedState(state: FeedState): void {
  state.status = "idle";
  state.posts = [];
  state.pending = [];
  state.cursor = null;
  state.loadingMore = false;
  state.error = null;
  state.loadMoreError = null;
}

export function feedIdentity(feed: TimelineFeed): string {
  switch (feed.kind) {
    case "feed":
      return `feed:${feed.uri}`;
    case "list":
      return `list:${feed.uri}`;
    case "author":
      return `author:${feed.actor}`;
    case "likes":
    case "media":
    case "video":
    case "replies":
    case "reposts":
      return `${feed.kind}:${feed.actor ?? ""}`;
    default:
      return feed.kind;
  }
}

export function sameFeed(a: TimelineFeed, b: TimelineFeed): boolean {
  return feedIdentity(a) === feedIdentity(b);
}

export function mapPosts(posts: WirePost[]): TimelinePost[] {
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

export function queueUnseen(state: FeedState, wirePosts: WirePost[]): void {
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
    if (optimisticIds.has(post.id)) {
      const mapped = mapWirePost(post);
      if (!replacements.has(mapped.id)) replacements.set(mapped.id, mapped);
      continue;
    }
    if (seen.has(post.id)) continue;
    seen.add(post.id);
    fresh.push(mapWirePost(post));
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

export function applyPending(state: FeedState): void {
  if (state.pending.length === 0) return;
  state.posts = [...state.pending, ...state.posts];
  state.pending = [];
}

export function feedIncludesOwnPost(feed: TimelineFeed, post: TimelinePost): boolean {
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

export function prependOptimisticPost(state: FeedState, post: TimelinePost): void {
  if (
    state.posts.some((item) => item.id === post.id) ||
    state.pending.some((item) => item.id === post.id)
  ) {
    return;
  }
  state.posts = [post, ...state.posts];
}

export function removeActorPostsFromState(state: FeedState, did: string): void {
  if (state.posts.some((post) => post.author.did === did)) {
    state.posts = state.posts.filter((post) => post.author.did !== did);
  }
  if (state.pending.some((post) => post.author.did === did)) {
    state.pending = state.pending.filter((post) => post.author.did !== did);
  }
}

export function removePostFromState(state: FeedState, uri: string): void {
  if (state.posts.some((post) => post.id === uri)) {
    state.posts = state.posts.filter((post) => post.id !== uri);
  }
  if (state.pending.some((post) => post.id === uri)) {
    state.pending = state.pending.filter((post) => post.id !== uri);
  }
}
