import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { registerColumnState } from "$lib/state/columnRegistry";
import { toAppError, type AppError } from "$lib/domain/errors";
import { mapWirePost, type WireTimelinePage } from "$lib/domain/feedWire";
import type { TimelinePost } from "$lib/domain/post";

export type SearchTab = "posts" | "people";
export type SearchStatus = "idle" | "loading" | "ready" | "error";

export interface ActorResult {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  description?: string | null;
}

export interface SearchState {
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
}

interface WireActorSearchPage {
  actors: ActorResult[];
  cursor?: string | null;
}

function emptySearchState(): SearchState {
  return {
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
  };
}

/** Search shown by the full-screen search view and right rail shortcuts. */
export const searchState = $state<SearchState>(emptySearchState());

const columnStates = $state<Record<string, SearchState>>({});
const IDLE_SEARCH_STATE: SearchState = emptySearchState();
const requestIds = new WeakMap<SearchState, number>();

/** Get the state for a deck search column without mutating any state. */
export function searchColumnState(columnId: string): SearchState {
  return columnStates[columnId] ?? IDLE_SEARCH_STATE;
}

/** Create (or keep) a deck search column's state outside derived/rendering. */
export function ensureSearchColumnState(columnId: string): SearchState {
  const existing = columnStates[columnId];
  if (existing) return existing;
  const created = emptySearchState();
  columnStates[columnId] = created;
  return columnStates[columnId];
}

export function removeSearchColumnState(columnId: string): void {
  const existing = columnStates[columnId];
  if (existing) nextRequestId(existing);
  delete columnStates[columnId];
}

registerColumnState("search", {
  create: (columnId) => {
    ensureSearchColumnState(columnId);
  },
  remove: removeSearchColumnState,
});

function nextRequestId(state: SearchState): number {
  const id = (requestIds.get(state) ?? 0) + 1;
  requestIds.set(state, id);
  return id;
}

function currentRequestId(state: SearchState): number {
  return requestIds.get(state) ?? 0;
}

function clearResults(state: SearchState): void {
  state.posts = [];
  state.postsCursor = null;
  state.actors = [];
  state.actorsCursor = null;
  state.loadingMore = false;
  state.error = null;
  state.loadMoreError = null;
}

function resetSearchState(state: SearchState): void {
  nextRequestId(state);
  clearResults(state);
  state.query = "";
  state.submitted = "";
  state.status = "idle";
  state.tab = "posts";
}

async function runSearchInto(
  state: SearchState,
  query?: string,
): Promise<void> {
  const raw = query ?? state.query;
  const q = raw.trim();
  state.query = raw;
  state.submitted = q;
  const id = nextRequestId(state);
  clearResults(state);

  if (!q) {
    state.status = "idle";
    return;
  }
  if (!isTauriRuntime() || auth.status !== "ready") {
    state.status = "idle";
    return;
  }

  const selection = auth.selection;
  state.status = "loading";

  try {
    const [postsPage, actorsPage] = await Promise.all([
      invoke<WireTimelinePage>("search_posts", { query: q, cursor: null }),
      invoke<WireActorSearchPage>("search_actors", {
        query: q,
        cursor: null,
      }),
    ]);
    if (
      id !== currentRequestId(state) ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    state.posts = postsPage.posts.map(mapWirePost);
    state.postsCursor = postsPage.cursor ?? null;
    state.actors = actorsPage.actors;
    state.actorsCursor = actorsPage.cursor ?? null;
    state.status = "ready";
  } catch (error) {
    if (
      id !== currentRequestId(state) ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    state.error = toAppError(error, "search");
    state.status = "error";
  }
}

async function loadMoreInto(
  state: SearchState,
  tab: SearchTab,
): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (state.status !== "ready" || state.loadingMore) return;
  const cursor =
    tab === "posts" ? state.postsCursor : state.actorsCursor;
  const q = state.submitted;
  if (!cursor || !q) return;

  const id = currentRequestId(state);
  const selection = auth.selection;
  state.loadingMore = true;
  state.loadMoreError = null;

  try {
    if (tab === "posts") {
      const page = await invoke<WireTimelinePage>("search_posts", {
        query: q,
        cursor,
      });
      if (
        id !== currentRequestId(state) ||
        auth.status !== "ready" ||
        auth.selection !== selection
      ) {
        return;
      }
      const existing = new Set(state.posts.map((post) => post.id));
      const next = page.posts
        .map(mapWirePost)
        .filter((post) => !existing.has(post.id));
      state.posts = [...state.posts, ...next];
      state.postsCursor = page.cursor ?? null;
    } else {
      const page = await invoke<WireActorSearchPage>("search_actors", {
        query: q,
        cursor,
      });
      if (
        id !== currentRequestId(state) ||
        auth.status !== "ready" ||
        auth.selection !== selection
      ) {
        return;
      }
      const existing = new Set(state.actors.map((actor) => actor.did));
      const next = page.actors.filter((actor) => !existing.has(actor.did));
      state.actors = [...state.actors, ...next];
      state.actorsCursor = page.cursor ?? null;
    }
  } catch (error) {
    if (
      id === currentRequestId(state) &&
      auth.status === "ready" &&
      auth.selection === selection
    ) {
      state.loadMoreError = toAppError(error, "search");
    }
  } finally {
    if (id === currentRequestId(state)) state.loadingMore = false;
  }
}

export function runSearch(query?: string): Promise<void> {
  return runSearchInto(searchState, query);
}

export function runColumnSearch(
  columnId: string,
  query?: string,
): Promise<void> {
  return runSearchInto(ensureSearchColumnState(columnId), query);
}

export function loadMoreSearch(tab: SearchTab): Promise<void> {
  return loadMoreInto(searchState, tab);
}

export function loadMoreColumnSearch(
  columnId: string,
  tab: SearchTab,
): Promise<void> {
  return loadMoreInto(ensureSearchColumnState(columnId), tab);
}

export function clearSearch(): void {
  resetSearchState(searchState);
  for (const state of Object.values(columnStates)) {
    resetSearchState(state);
  }
}
