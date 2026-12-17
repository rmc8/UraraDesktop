import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/auth.svelte";
import { toAppError, type AppError } from "$lib/errors";
import { mapWirePost, type WirePost } from "$lib/feedWire";
import type { TimelinePost } from "$lib/post";

interface WireThreadReply {
  post: WirePost;
  replies: WireThreadReply[];
}

interface WireThreadView {
  focus: WirePost;
  parents: WirePost[];
  replies: WireThreadReply[];
}

export interface ThreadReply {
  post: TimelinePost;
  replies: ThreadReply[];
}

export type ThreadStatus = "idle" | "loading" | "ready" | "error";

export const threadState = $state<{
  uri: string | null;
  status: ThreadStatus;
  focus: TimelinePost | null;
  parents: TimelinePost[];
  replies: ThreadReply[];
  error: AppError | null;
}>({
  uri: null,
  status: "idle",
  focus: null,
  parents: [],
  replies: [],
  error: null,
});

function mapReply(reply: WireThreadReply): ThreadReply {
  return {
    post: mapWirePost(reply.post),
    replies: reply.replies.map(mapReply),
  };
}

export async function loadThread(uri: string, force = false): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (!force && threadState.uri === uri && threadState.status === "ready") {
    return;
  }
  if (threadState.uri === uri && threadState.status === "loading") return;

  const selection = auth.selection;
  threadState.uri = uri;
  threadState.status = "loading";
  threadState.focus = null;
  threadState.parents = [];
  threadState.replies = [];
  threadState.error = null;

  try {
    const page = await invoke<WireThreadView>("get_post_thread", { uri });
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      threadState.uri !== uri
    ) {
      return;
    }
    threadState.focus = mapWirePost(page.focus);
    threadState.parents = page.parents.map(mapWirePost);
    threadState.replies = page.replies.map(mapReply);
    threadState.status = "ready";
  } catch (error) {
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      threadState.uri !== uri
    ) {
      return;
    }
    threadState.error = toAppError(error, "thread");
    threadState.status = "error";
  }
}

export function clearThread(): void {
  threadState.uri = null;
  threadState.status = "idle";
  threadState.focus = null;
  threadState.parents = [];
  threadState.replies = [];
  threadState.error = null;
}
