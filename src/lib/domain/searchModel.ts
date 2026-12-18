import type { ActorResult } from "$lib/domain/actorModel";
import type { AppError } from "$lib/domain/errors";
import type { TimelinePost } from "$lib/domain/post";

export type SearchTab = "posts" | "people";
export type SearchStatus = "idle" | "loading" | "ready" | "error";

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

export type { ActorResult };
