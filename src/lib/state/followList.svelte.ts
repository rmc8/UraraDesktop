import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import type { ActorResult } from "$lib/state/search.svelte";

export type FollowTab = "follows" | "followers";
export type FollowListStatus = "idle" | "loading" | "ready" | "error";

interface WireActorPage {
  actors: ActorResult[];
  cursor?: string | null;
}

export const followListState = $state<{
  open: boolean;
  actor: string | null;
  tab: FollowTab;
  status: FollowListStatus;
  actors: ActorResult[];
  cursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
}>({
  open: false,
  actor: null,
  tab: "follows",
  status: "idle",
  actors: [],
  cursor: null,
  loadingMore: false,
  error: null,
  loadMoreError: null,
});

let requestId = 0;

function commandFor(tab: FollowTab): string {
  return tab === "follows" ? "get_follows" : "get_followers";
}

export function openFollowList(
  actor: string,
  tab: FollowTab,
): Promise<void> {
  followListState.open = true;
  followListState.actor = actor;
  followListState.tab = tab;
  return loadFollowList();
}

export function closeFollowList(): void {
  followListState.open = false;
}

export function setFollowTab(tab: FollowTab): Promise<void> {
  if (followListState.tab === tab) return Promise.resolve();
  followListState.tab = tab;
  return loadFollowList();
}

export async function loadFollowList(): Promise<void> {
  const actor = followListState.actor;
  if (!actor) return;
  requestId += 1;
  const id = requestId;
  followListState.actors = [];
  followListState.cursor = null;
  followListState.loadingMore = false;
  followListState.error = null;
  followListState.loadMoreError = null;

  if (!isTauriRuntime() || auth.status !== "ready") {
    followListState.status = "idle";
    return;
  }

  const tab = followListState.tab;
  const selection = auth.selection;
  followListState.status = "loading";
  try {
    const page = await invoke<WireActorPage>(commandFor(tab), {
      actor,
      cursor: null,
    });
    if (
      id !== requestId ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    followListState.actors = page.actors;
    followListState.cursor = page.cursor ?? null;
    followListState.status = "ready";
  } catch (error) {
    if (id !== requestId || auth.selection !== selection) return;
    followListState.error = toAppError(error, "follows");
    followListState.status = "error";
  }
}

export async function loadMoreFollowList(): Promise<void> {
  const actor = followListState.actor;
  const cursor = followListState.cursor;
  if (
    !actor ||
    !cursor ||
    followListState.status !== "ready" ||
    followListState.loadingMore ||
    !isTauriRuntime() ||
    auth.status !== "ready"
  ) {
    return;
  }
  const id = requestId;
  const tab = followListState.tab;
  const selection = auth.selection;
  followListState.loadingMore = true;
  followListState.loadMoreError = null;
  try {
    const page = await invoke<WireActorPage>(commandFor(tab), {
      actor,
      cursor,
    });
    if (
      id !== requestId ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    const existing = new Set(followListState.actors.map((item) => item.did));
    const next = page.actors.filter((item) => !existing.has(item.did));
    followListState.actors = [...followListState.actors, ...next];
    followListState.cursor = page.cursor ?? null;
  } catch (error) {
    if (
      id === requestId &&
      auth.status === "ready" &&
      auth.selection === selection
    ) {
      followListState.loadMoreError = toAppError(error, "follows");
    }
  } finally {
    if (id === requestId) followListState.loadingMore = false;
  }
}

export function clearFollowList(): void {
  requestId += 1;
  followListState.open = false;
  followListState.actor = null;
  followListState.tab = "follows";
  followListState.status = "idle";
  followListState.actors = [];
  followListState.cursor = null;
  followListState.loadingMore = false;
  followListState.error = null;
  followListState.loadMoreError = null;
}
