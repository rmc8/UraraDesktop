import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/auth.svelte";
import { toAppError, type AppError } from "$lib/errors";
import { mapWirePost, type WireTimelinePage } from "$lib/feedWire";
import type { TimelinePost } from "$lib/post";

export type SearchTab = "posts" | "people";
export type SearchStatus = "idle" | "loading" | "ready" | "error";

export interface ActorResult {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  description?: string | null;
}

interface WireActorSearchPage {
  actors: ActorResult[];
  cursor?: string | null;
}

export const searchState = $state<{
  query: string;
  submitted: string;
  tab: SearchTab;
  status: SearchStatus;
  posts: TimelinePost[];
  postsCursor: string | null;
  actors: ActorResult[];
  actorsCursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
}>({
  query: "",
  submitted: "",
  tab: "posts",
  status: "idle",
  posts: [],
  postsCursor: null,
  actors: [],
  actorsCursor: null,
  loadingMore: false,
  error: null,
  loadMoreError: null,
});

let requestId = 0;

function clearResults() {
  searchState.posts = [];
  searchState.postsCursor = null;
  searchState.actors = [];
  searchState.actorsCursor = null;
  searchState.loadingMore = false;
  searchState.error = null;
  searchState.loadMoreError = null;
}

export async function runSearch(query = searchState.query): Promise<void> {
  const q = query.trim();
  searchState.query = query;
  searchState.submitted = q;
  requestId += 1;
  const id = requestId;
  clearResults();

  if (!q) {
    searchState.status = "idle";
    return;
  }
  if (!isTauriRuntime() || auth.status !== "ready") {
    searchState.status = "idle";
    return;
  }

  const selection = auth.selection;
  searchState.status = "loading";

  try {
    const [postsPage, actorsPage] = await Promise.all([
      invoke<WireTimelinePage>("search_posts", { query: q, cursor: null }),
      invoke<WireActorSearchPage>("search_actors", { query: q, cursor: null }),
    ]);
    if (
      id !== requestId ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    searchState.posts = postsPage.posts.map(mapWirePost);
    searchState.postsCursor = postsPage.cursor ?? null;
    searchState.actors = actorsPage.actors;
    searchState.actorsCursor = actorsPage.cursor ?? null;
    searchState.status = "ready";
  } catch (error) {
    if (id !== requestId || auth.selection !== selection) return;
    searchState.error = toAppError(error, "search");
    searchState.status = "error";
  }
}

export async function loadMoreSearch(tab: SearchTab): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (searchState.status !== "ready" || searchState.loadingMore) return;
  const cursor =
    tab === "posts" ? searchState.postsCursor : searchState.actorsCursor;
  const q = searchState.submitted;
  if (!cursor || !q) return;

  const id = requestId;
  const selection = auth.selection;
  searchState.loadingMore = true;
  searchState.loadMoreError = null;

  try {
    if (tab === "posts") {
      const page = await invoke<WireTimelinePage>("search_posts", {
        query: q,
        cursor,
      });
      if (
        id !== requestId ||
        auth.status !== "ready" ||
        auth.selection !== selection
      ) {
        return;
      }
      const existing = new Set(searchState.posts.map((post) => post.id));
      const next = page.posts
        .map(mapWirePost)
        .filter((post) => !existing.has(post.id));
      searchState.posts = [...searchState.posts, ...next];
      searchState.postsCursor = page.cursor ?? null;
    } else {
      const page = await invoke<WireActorSearchPage>("search_actors", {
        query: q,
        cursor,
      });
      if (
        id !== requestId ||
        auth.status !== "ready" ||
        auth.selection !== selection
      ) {
        return;
      }
      const existing = new Set(searchState.actors.map((actor) => actor.did));
      const next = page.actors.filter((actor) => !existing.has(actor.did));
      searchState.actors = [...searchState.actors, ...next];
      searchState.actorsCursor = page.cursor ?? null;
    }
  } catch (error) {
    if (
      id === requestId &&
      auth.status === "ready" &&
      auth.selection === selection
    ) {
      searchState.loadMoreError = toAppError(error, "search");
    }
  } finally {
    if (id === requestId) searchState.loadingMore = false;
  }
}

export function clearSearch(): void {
  requestId += 1;
  clearResults();
  searchState.query = "";
  searchState.submitted = "";
  searchState.status = "idle";
  searchState.tab = "posts";
}
