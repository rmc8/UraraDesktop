import { listExploreFeeds } from "$lib/api/timeline";
import { toAppError, type AppError } from "$lib/domain/errors";
import type { ExploreFeedSummary } from "$lib/domain/timelineFeed";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";

export interface ExploreState {
  status: "idle" | "loading" | "ready" | "error";
  feeds: ExploreFeedSummary[];
  error: AppError | null;
}

/** Discoverable feed generators shown in the search/explore panel. */
export const exploreState = $state<ExploreState>({
  status: "idle",
  feeds: [],
  error: null,
});

let requestToken = 0;
let loadedSelection: number | null = null;

/** Load suggested and popular feeds once per account. */
export async function loadExploreFeeds(force = false): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const selection = auth.selection;
  if (exploreState.status === "loading" && loadedSelection === selection) {
    return;
  }
  if (!force && exploreState.status === "ready" && loadedSelection === selection) {
    return;
  }

  loadedSelection = selection;
  const token = ++requestToken;
  exploreState.status = "loading";
  exploreState.error = null;

  try {
    const feeds = await listExploreFeeds();
    if (
      token !== requestToken ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    exploreState.feeds = feeds;
    exploreState.status = "ready";
  } catch (error) {
    if (
      token !== requestToken ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    exploreState.error = toAppError(error, "explore");
    exploreState.status = "error";
  }
}

/** Reset cached explore feeds when the active account changes. */
export function clearExploreFeeds(): void {
  requestToken += 1;
  loadedSelection = null;
  exploreState.status = "idle";
  exploreState.feeds = [];
  exploreState.error = null;
}
