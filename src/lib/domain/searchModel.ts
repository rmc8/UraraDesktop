import type { ActorResult } from "$lib/domain/actorModel";
import type { AppError } from "$lib/domain/errors";
import type { TimelinePost } from "$lib/domain/post";

export type SearchTab = "posts" | "people";
export type SearchStatus = "idle" | "loading" | "ready" | "error";
export type SearchPostSort = "" | "latest" | "top";

export interface SearchFilters {
  since: string;
  until: string;
  lang: string;
  domain: string;
  author: string;
  mentions: string;
  sort: SearchPostSort;
  exactPhrase: boolean;
}

export function emptySearchFilters(): SearchFilters {
  return {
    since: "",
    until: "",
    lang: "",
    domain: "",
    author: "",
    mentions: "",
    sort: "",
    exactPhrase: false,
  };
}

/** Query text sent to searchPosts, quoting the query for exact-phrase mode. */
export function searchQueryText(
  query: string,
  filters: SearchFilters,
): string {
  const trimmed = query.trim();
  if (!filters.exactPhrase || trimmed.length === 0) return trimmed;
  if (trimmed.startsWith('"') && trimmed.endsWith('"')) return trimmed;
  return `"${trimmed.replace(/"/g, "")}"`;
}

export type SearchPostsFiltersPayload = Partial<{
  since: string;
  until: string;
  lang: string;
  domain: string;
  author: string;
  mentions: string;
  sort: string;
}>;

export function searchFiltersPayload(
  filters: SearchFilters,
): SearchPostsFiltersPayload | undefined {
  const payload: SearchPostsFiltersPayload = {};
  const since = filters.since.trim();
  const until = filters.until.trim();
  const lang = filters.lang.trim();
  const domain = filters.domain.trim();
  const author = filters.author.trim().replace(/^@/, "");
  const mentions = filters.mentions.trim().replace(/^@/, "");
  const sort = filters.sort.trim();
  if (since) payload.since = since;
  if (until) payload.until = until;
  if (lang) payload.lang = lang;
  if (domain) payload.domain = domain;
  if (author) payload.author = author;
  if (mentions) payload.mentions = mentions;
  if (sort) payload.sort = sort;
  return Object.keys(payload).length > 0 ? payload : undefined;
}

export interface SearchState {
  query: string;
  submitted: string;
  tab: SearchTab;
  status: SearchStatus;
  filters: SearchFilters;
  posts: TimelinePost[];
  postsCursor: string | null;
  actors: ActorResult[];
  actorsCursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
}

export type { ActorResult };
