import { invoke } from "@tauri-apps/api/core";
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

export type TimelineStatus = "idle" | "loading" | "ready" | "error";

export const timeline = $state<{
  status: TimelineStatus;
  posts: TimelinePost[];
  cursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
}>({
  status: "idle",
  posts: [],
  cursor: null,
  loadingMore: false,
  error: null,
  loadMoreError: null,
});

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

export async function loadTimeline(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (timeline.status === "loading") return;

  timeline.status = "loading";
  timeline.error = null;

  try {
    const page = await invoke<WireTimelinePage>("get_timeline", {
      cursor: null,
    });
    timeline.posts = page.posts.map(mapPost);
    timeline.cursor = page.cursor ?? null;
    timeline.status = "ready";
  } catch (error) {
    timeline.error = toAppError(error, "timeline");
    timeline.status = "error";
  }
}

export async function loadMoreTimeline(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (timeline.status !== "ready" || timeline.loadingMore || !timeline.cursor)
    return;

  timeline.loadingMore = true;
  timeline.loadMoreError = null;

  try {
    const page = await invoke<WireTimelinePage>("get_timeline", {
      cursor: timeline.cursor,
    });
    const existing = new Set(timeline.posts.map((post) => post.id));
    const next = page.posts.map(mapPost).filter((post) => !existing.has(post.id));
    timeline.posts = [...timeline.posts, ...next];
    timeline.cursor = page.cursor ?? null;
  } catch (error) {
    timeline.loadMoreError = toAppError(error, "timeline");
  } finally {
    timeline.loadingMore = false;
  }
}

export function clearTimeline(): void {
  timeline.status = "idle";
  timeline.posts = [];
  timeline.cursor = null;
  timeline.loadingMore = false;
  timeline.error = null;
  timeline.loadMoreError = null;
}
