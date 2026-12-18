import {
  getPostLikes,
  getPostQuotes,
  getPostReposts,
} from "$lib/api/postReactions";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import type { ActorResult } from "$lib/domain/actorModel";
import { mapWirePost } from "$lib/domain/feedWire";
import type { TimelinePost } from "$lib/domain/post";

export type PostReactionsTab = "likes" | "reposts" | "quotes";

export const postReactionsUi = $state<{
  open: boolean;
  post: TimelinePost | null;
  tab: PostReactionsTab;
  actors: ActorResult[];
  posts: TimelinePost[];
  cursor: string | null;
  status: "idle" | "loading" | "ready" | "error";
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
}>({
  open: false,
  post: null,
  tab: "likes",
  actors: [],
  posts: [],
  cursor: null,
  status: "idle",
  loadingMore: false,
  error: null,
  loadMoreError: null,
});

let requestToken = 0;

function resetList(): void {
  postReactionsUi.actors = [];
  postReactionsUi.posts = [];
  postReactionsUi.cursor = null;
  postReactionsUi.status = "idle";
  postReactionsUi.loadingMore = false;
  postReactionsUi.error = null;
  postReactionsUi.loadMoreError = null;
}

export function openPostReactions(
  post: TimelinePost,
  tab: PostReactionsTab,
): void {
  postReactionsUi.post = post;
  postReactionsUi.tab = tab;
  postReactionsUi.open = true;
  resetList();
  void loadPostReactions(true);
}

export function closePostReactions(): void {
  postReactionsUi.open = false;
  postReactionsUi.post = null;
  requestToken += 1;
  resetList();
}

export function switchPostReactionsTab(tab: PostReactionsTab): void {
  if (postReactionsUi.tab === tab) return;
  postReactionsUi.tab = tab;
  resetList();
  void loadPostReactions(true);
}

export async function loadPostReactions(force = false): Promise<void> {
  const post = postReactionsUi.post;
  if (!post || !isTauriRuntime() || auth.status !== "ready") return;
  if (!force && postReactionsUi.status === "loading") return;
  const tab = postReactionsUi.tab;
  const selection = auth.selection;
  const token = ++requestToken;
  postReactionsUi.status = "loading";
  postReactionsUi.error = null;
  postReactionsUi.loadMoreError = null;

  try {
    if (tab === "quotes") {
      const page = await getPostQuotes(post.id, null);
      if (token !== requestToken || auth.selection !== selection) return;
      postReactionsUi.posts = page.posts.map(mapWirePost);
      postReactionsUi.cursor = page.cursor ?? null;
    } else {
      const page =
        tab === "likes"
          ? await getPostLikes(post.id, null)
          : await getPostReposts(post.id, null);
      if (token !== requestToken || auth.selection !== selection) return;
      postReactionsUi.actors = page.actors;
      postReactionsUi.cursor = page.cursor ?? null;
    }
    postReactionsUi.status = "ready";
  } catch (error) {
    if (token !== requestToken || auth.selection !== selection) return;
    postReactionsUi.error = toAppError(error, "timeline");
    postReactionsUi.status = "error";
  }
}

export async function loadMorePostReactions(): Promise<void> {
  const post = postReactionsUi.post;
  if (
    !post ||
    !isTauriRuntime() ||
    auth.status !== "ready" ||
    postReactionsUi.status !== "ready" ||
    postReactionsUi.loadingMore ||
    !postReactionsUi.cursor
  ) {
    return;
  }
  const tab = postReactionsUi.tab;
  const cursor = postReactionsUi.cursor;
  const selection = auth.selection;
  const token = requestToken;
  postReactionsUi.loadingMore = true;
  postReactionsUi.loadMoreError = null;
  try {
    if (tab === "quotes") {
      const page = await getPostQuotes(post.id, cursor);
      if (token !== requestToken || auth.selection !== selection) return;
      const existing = new Set(postReactionsUi.posts.map((item) => item.id));
      const next = page.posts
        .map(mapWirePost)
        .filter((item) => !existing.has(item.id));
      postReactionsUi.posts = [...postReactionsUi.posts, ...next];
      postReactionsUi.cursor = page.cursor ?? null;
    } else {
      const page =
        tab === "likes"
          ? await getPostLikes(post.id, cursor)
          : await getPostReposts(post.id, cursor);
      if (token !== requestToken || auth.selection !== selection) return;
      const existing = new Set(postReactionsUi.actors.map((item) => item.did));
      const next = page.actors.filter((item) => !existing.has(item.did));
      postReactionsUi.actors = [...postReactionsUi.actors, ...next];
      postReactionsUi.cursor = page.cursor ?? null;
    }
  } catch (error) {
    if (token === requestToken && auth.selection === selection) {
      postReactionsUi.loadMoreError = toAppError(error, "timeline");
    }
  } finally {
    if (token === requestToken) postReactionsUi.loadingMore = false;
  }
}
