import { searchActors, searchPosts } from "$lib/api/search";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { registerColumnState } from "$lib/state/columnRegistry";
import { setColumnTitle } from "$lib/state/deck.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import { mapWirePost } from "$lib/domain/feedWire";
import type { TimelinePost } from "$lib/domain/post";
import type {
  SearchState,
  SearchStatus,
  SearchTab,
} from "$lib/domain/searchModel";
import {
  emptySearchFilters,
  searchFiltersPayload,
  searchQueryText,
} from "$lib/domain/searchModel";
import {
  addRecentQuery,
  addSavedQuery,
  normalizeSearchQuery,
  parseStoredQueries,
  SAVED_SEARCH_LIMIT,
  SEARCH_HISTORY_LIMIT,
} from "$lib/domain/searchHistory";

export type {
  ActorResult,
  SearchState,
  SearchStatus,
  SearchTab,
} from "$lib/domain/searchModel";

function emptySearchState(): SearchState {
  return {
    query: "",
    submitted: "",
    tab: "posts",
    status: "idle",
    filters: emptySearchFilters(),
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

/** Recent and saved queries scoped to the active account. */
export const searchHistory = $state<{ queries: string[]; saved: string[] }>({
  queries: [],
  saved: [],
});

const RECENT_STORAGE_PREFIX = "urara-desktop.search-history";
const SAVED_STORAGE_PREFIX = "urara-desktop.saved-searches";
let historyDid: string | null = null;

function historyStorageKey(prefix: string, did: string | null): string {
  return `${prefix}.${did ?? "guest"}`;
}

function readStoredQueries(prefix: string, limit: number): string[] {
  try {
    const raw = localStorage.getItem(historyStorageKey(prefix, historyDid));
    return parseStoredQueries(raw, limit);
  } catch {
    return [];
  }
}

function writeStoredQueries(prefix: string, queries: string[]): void {
  try {
    localStorage.setItem(
      historyStorageKey(prefix, historyDid),
      JSON.stringify(queries),
    );
  } catch {
    // storage may be unavailable in private contexts
  }
}

/** Load recent and saved searches for the active account (or guest). */
export function switchSearchAccount(did: string | null): void {
  const next = did?.trim() || null;
  historyDid = next;
  searchHistory.queries = readStoredQueries(
    RECENT_STORAGE_PREFIX,
    SEARCH_HISTORY_LIMIT,
  );
  searchHistory.saved = readStoredQueries(
    SAVED_STORAGE_PREFIX,
    SAVED_SEARCH_LIMIT,
  );
}

function recordSearchQuery(query: string): void {
  const next = addRecentQuery(searchHistory.queries, query);
  const unchanged =
    next.length === searchHistory.queries.length &&
    next.every((item, index) => item === searchHistory.queries[index]);
  if (unchanged) return;
  searchHistory.queries = next;
  writeStoredQueries(RECENT_STORAGE_PREFIX, next);
}

export function removeSearchHistory(query: string): void {
  const key = query.toLowerCase();
  const next = searchHistory.queries.filter(
    (item) => item.toLowerCase() !== key,
  );
  searchHistory.queries = next;
  writeStoredQueries(RECENT_STORAGE_PREFIX, next);
}

export function clearSearchHistory(): void {
  searchHistory.queries = [];
  writeStoredQueries(RECENT_STORAGE_PREFIX, []);
}

export function saveSearchQuery(query: string): void {
  const normalized = normalizeSearchQuery(query);
  if (!normalized) return;
  const next = addSavedQuery(searchHistory.saved, normalized);
  searchHistory.saved = next;
  writeStoredQueries(SAVED_STORAGE_PREFIX, next);
  recordSearchQuery(normalized);
}

export function removeSavedSearch(query: string): void {
  const key = query.toLowerCase();
  const next = searchHistory.saved.filter(
    (item) => item.toLowerCase() !== key,
  );
  searchHistory.saved = next;
  writeStoredQueries(SAVED_STORAGE_PREFIX, next);
}

export function isSavedSearch(query: string): boolean {
  const key = normalizeSearchQuery(query).toLowerCase();
  if (!key) return false;
  return searchHistory.saved.some((item) => item.toLowerCase() === key);
}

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
  state.filters = emptySearchFilters();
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
  recordSearchQuery(q);
  state.status = "loading";

  try {
    const [postsPage, actorsPage] = await Promise.all([
      searchPosts(
        searchQueryText(q, state.filters),
        null,
        searchFiltersPayload(state.filters),
      ),
      searchActors(q, null),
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
      const page = await searchPosts(
        searchQueryText(q, state.filters),
        cursor,
        searchFiltersPayload(state.filters),
      );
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
      const page = await searchActors(q, cursor);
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
  const state = ensureSearchColumnState(columnId);
  const raw = query ?? state.query;
  const q = raw.trim();
  if (q) setColumnTitle(columnId, q);
  return runSearchInto(state, raw);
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

function updatePostInSearchState(
  state: SearchState,
  uri: string,
  patch: Partial<TimelinePost>,
): void {
  if (state.posts.some((post) => post.id === uri)) {
    state.posts = state.posts.map((post) =>
      post.id === uri ? { ...post, ...patch } : post,
    );
  }
}

/** Patch a post across the search view and deck search columns. */
export function updatePostInSearch(
  uri: string,
  patch: Partial<TimelinePost>,
): void {
  updatePostInSearchState(searchState, uri, patch);
  for (const state of Object.values(columnStates)) {
    updatePostInSearchState(state, uri, patch);
  }
}
