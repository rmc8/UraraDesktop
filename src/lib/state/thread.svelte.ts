import { getPostThread } from "$lib/api/thread";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { registerColumnState } from "$lib/state/columnRegistry";
import { toAppError } from "$lib/domain/errors";
import { mapWirePost } from "$lib/domain/feedWire";
import type { TimelinePost } from "$lib/domain/post";
import type {
  ThreadReply,
  ThreadState,
  ThreadStatus,
  WireThreadReply,
} from "$lib/domain/threadModel";

export type {
  ThreadReply,
  ThreadState,
  ThreadStatus,
} from "$lib/domain/threadModel";

function emptyThreadState(): ThreadState {
  return {
    uri: null,
    status: "idle",
    focus: null,
    parents: [],
    replies: [],
    error: null,
  };
}

function resetThreadState(state: ThreadState): void {
  state.uri = null;
  state.status = "idle";
  state.focus = null;
  state.parents = [];
  state.replies = [];
  state.error = null;
}

/** Thread shown by the full-screen thread view. */
export const threadState = $state<ThreadState>(emptyThreadState());

const columnStates = $state<Record<string, ThreadState>>({});

export function createThreadColumnState(columnId: string): void {
  columnStates[columnId] = emptyThreadState();
}

export function threadColumnState(columnId: string): ThreadState {
  const existing = columnStates[columnId];
  if (existing) return existing;
  const created = emptyThreadState();
  columnStates[columnId] = created;
  return created;
}

export function removeThreadColumnState(columnId: string): void {
  delete columnStates[columnId];
}

registerColumnState("thread", {
  create: createThreadColumnState,
  remove: removeThreadColumnState,
});

function mapReply(reply: WireThreadReply): ThreadReply {
  return {
    post: mapWirePost(reply.post),
    replies: reply.replies.map(mapReply),
  };
}

async function fetchThreadInto(
  state: ThreadState,
  uri: string,
  force: boolean,
): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (!force && state.uri === uri && state.status === "ready") {
    return;
  }
  if (state.uri === uri && state.status === "loading") return;

  const selection = auth.selection;
  state.uri = uri;
  state.status = "loading";
  state.focus = null;
  state.parents = [];
  state.replies = [];
  state.error = null;

  try {
    const page = await getPostThread(uri);
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      state.uri !== uri
    ) {
      return;
    }
    state.focus = mapWirePost(page.focus);
    state.parents = page.parents.map(mapWirePost);
    state.replies = page.replies.map(mapReply);
    state.status = "ready";
  } catch (error) {
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      state.uri !== uri
    ) {
      return;
    }
    state.error = toAppError(error, "thread");
    state.status = "error";
  }
}

export function loadThread(uri: string, force = false): Promise<void> {
  return fetchThreadInto(threadState, uri, force);
}

export function loadThreadColumn(
  columnId: string,
  uri: string,
  force = false,
): Promise<void> {
  return fetchThreadInto(threadColumnState(columnId), uri, force);
}

function updatePostInThreadState(
  state: ThreadState,
  uri: string,
  patch: Partial<TimelinePost>,
): void {
  const applyPost = (post: TimelinePost) =>
    post.id === uri ? { ...post, ...patch } : post;
  const applyReplies = (replies: ThreadReply[]): ThreadReply[] =>
    replies.map((reply) => ({
      post: applyPost(reply.post),
      replies: applyReplies(reply.replies),
    }));
  if (state.focus?.id === uri) state.focus = applyPost(state.focus);
  if (state.parents.some((post) => post.id === uri)) {
    state.parents = state.parents.map(applyPost);
  }
  state.replies = applyReplies(state.replies);
}

/** Patch a post across loaded thread views, including nested replies. */
export function updatePostInThreads(
  uri: string,
  patch: Partial<TimelinePost>,
): void {
  updatePostInThreadState(threadState, uri, patch);
  for (const state of Object.values(columnStates)) {
    updatePostInThreadState(state, uri, patch);
  }
}

function removeFromThreadState(state: ThreadState, uri: string): void {
  if (state.focus?.id === uri) state.focus = null;
  state.parents = state.parents.filter((post) => post.id !== uri);
  const prune = (replies: ThreadReply[]): ThreadReply[] =>
    replies
      .filter((reply) => reply.post.id !== uri)
      .map((reply) => ({ ...reply, replies: prune(reply.replies) }));
  state.replies = prune(state.replies);
}

function removeActorFromThreadState(state: ThreadState, did: string): void {
  if (state.focus?.author.did === did) state.focus = null;
  state.parents = state.parents.filter((post) => post.author.did !== did);
  const prune = (replies: ThreadReply[]): ThreadReply[] =>
    replies
      .filter((reply) => reply.post.author.did !== did)
      .map((reply) => ({ ...reply, replies: prune(reply.replies) }));
  state.replies = prune(state.replies);
}

/** Remove all loaded posts by an actor from thread views (after blocking). */
export function removeActorFromThread(did: string): void {
  removeActorFromThreadState(threadState, did);
  for (const state of Object.values(columnStates)) {
    removeActorFromThreadState(state, did);
  }
}

/** Remove a deleted post from loaded thread views. */
export function removePostFromThread(uri: string): void {
  removeFromThreadState(threadState, uri);
  for (const state of Object.values(columnStates)) {
    removeFromThreadState(state, uri);
  }
}

export function clearThread(): void {
  resetThreadState(threadState);
  for (const key of Object.keys(columnStates)) delete columnStates[key];
}
