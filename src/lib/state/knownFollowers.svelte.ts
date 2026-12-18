import { getKnownFollowers } from "$lib/api/follows";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import type { ActorResult } from "$lib/domain/actorModel";
import { toAppError, type AppError } from "$lib/domain/errors";

export type KnownFollowersStatus = "idle" | "loading" | "ready" | "error";

export const knownFollowersState = $state<{
  open: boolean;
  actor: string | null;
  status: KnownFollowersStatus;
  actors: ActorResult[];
  cursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
}>({
  open: false,
  actor: null,
  status: "idle",
  actors: [],
  cursor: null,
  loadingMore: false,
  error: null,
  loadMoreError: null,
});

let requestId = 0;

export function openKnownFollowers(actor: string): Promise<void> {
  knownFollowersState.open = true;
  knownFollowersState.actor = actor;
  return loadKnownFollowers();
}

export function closeKnownFollowers(): void {
  knownFollowersState.open = false;
}

export async function loadKnownFollowers(): Promise<void> {
  const actor = knownFollowersState.actor;
  if (!actor) return;
  requestId += 1;
  const id = requestId;
  knownFollowersState.actors = [];
  knownFollowersState.cursor = null;
  knownFollowersState.loadingMore = false;
  knownFollowersState.error = null;
  knownFollowersState.loadMoreError = null;

  if (!isTauriRuntime() || auth.status !== "ready") {
    knownFollowersState.status = "idle";
    return;
  }

  const selection = auth.selection;
  knownFollowersState.status = "loading";
  try {
    const page = await getKnownFollowers(actor, null);
    if (
      id !== requestId ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    knownFollowersState.actors = page.actors;
    knownFollowersState.cursor = page.cursor ?? null;
    knownFollowersState.status = "ready";
  } catch (error) {
    if (id !== requestId || auth.selection !== selection) return;
    knownFollowersState.error = toAppError(error, "follows");
    knownFollowersState.status = "error";
  }
}

export async function loadMoreKnownFollowers(): Promise<void> {
  const actor = knownFollowersState.actor;
  const cursor = knownFollowersState.cursor;
  if (
    !actor ||
    !cursor ||
    knownFollowersState.status !== "ready" ||
    knownFollowersState.loadingMore ||
    !isTauriRuntime() ||
    auth.status !== "ready"
  ) {
    return;
  }
  const id = requestId;
  const selection = auth.selection;
  knownFollowersState.loadingMore = true;
  knownFollowersState.loadMoreError = null;
  try {
    const page = await getKnownFollowers(actor, cursor);
    if (
      id !== requestId ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    const existing = new Set(knownFollowersState.actors.map((item) => item.did));
    const next = page.actors.filter((item) => !existing.has(item.did));
    knownFollowersState.actors = [...knownFollowersState.actors, ...next];
    knownFollowersState.cursor = page.cursor ?? null;
  } catch (error) {
    if (
      id === requestId &&
      auth.status === "ready" &&
      auth.selection === selection
    ) {
      knownFollowersState.loadMoreError = toAppError(error, "follows");
    }
  } finally {
    if (id === requestId) knownFollowersState.loadingMore = false;
  }
}

export function clearKnownFollowers(): void {
  requestId += 1;
  knownFollowersState.open = false;
  knownFollowersState.actor = null;
  knownFollowersState.status = "idle";
  knownFollowersState.actors = [];
  knownFollowersState.cursor = null;
  knownFollowersState.loadingMore = false;
  knownFollowersState.error = null;
  knownFollowersState.loadMoreError = null;
}
