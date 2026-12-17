import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/auth.svelte";
import { toAppError, type AppError } from "$lib/errors";
import { nav } from "$lib/navigation.svelte";
import type { TimelinePost } from "$lib/post";
import { loadProfile } from "$lib/profile.svelte";
import { loadThread, threadState } from "$lib/thread.svelte";
import { refreshAllTimelines } from "$lib/timeline.svelte";

export type ComposeMode = "new" | "reply" | "quote";

export interface PostRef {
  uri: string;
  cid: string;
}

/** Base64-encoded image attachment passed to the `create_post` command. */
export interface ComposeImage {
  data: string;
  mimeType: string;
  alt: string;
  width?: number;
  height?: number;
}

export interface PublishOptions {
  images?: ComposeImage[];
  replyRoot?: PostRef;
  replyParent?: PostRef;
}

interface WireThreadRef {
  focus: { id: string; cid?: string };
  parents: { id: string; cid?: string }[];
}

export const composeState = $state<{
  open: boolean;
  mode: ComposeMode;
  target: TimelinePost | null;
}>({
  open: false,
  mode: "new",
  target: null,
});

export function openComposer(): void {
  composeState.mode = "new";
  composeState.target = null;
  composeState.open = true;
}

export function openReply(post: TimelinePost): void {
  composeState.mode = "reply";
  composeState.target = post;
  composeState.open = true;
}

export function openQuote(post: TimelinePost): void {
  composeState.mode = "quote";
  composeState.target = post;
  composeState.open = true;
}

export function closeComposer(): void {
  composeState.open = false;
}

function composeError(detail: string): AppError {
  return { code: "compose", detail };
}

function postRef(post: { id: string; cid?: string }): PostRef {
  if (!post.cid) throw composeError("post CID is missing");
  return { uri: post.id, cid: post.cid };
}

async function resolveReply(
  post: TimelinePost,
): Promise<{ root: PostRef; parent: PostRef }> {
  const parent = postRef(post);
  const view = await invoke<WireThreadRef>("get_post_thread", {
    uri: post.id,
  });
  const rootPost = view.parents[0] ?? view.focus;
  return { root: postRef(rootPost), parent };
}

/**
 * Create a post, reply, or quote for the active account and refresh the
 * affected views. Throws an {@link AppError} for the caller to display.
 */
export async function publishPost(
  text: string,
  mode: ComposeMode,
  target: TimelinePost | null,
  options: PublishOptions = {},
): Promise<PostRef> {
  if (!isTauriRuntime() || auth.status !== "ready") {
    throw composeError("not authenticated");
  }
  const trimmed = text.trim();
  const images = options.images ?? [];
  if (mode !== "quote" && !trimmed && images.length === 0) {
    throw composeError("post text is empty");
  }

  const selection = auth.selection;
  let replyRoot: PostRef | undefined;
  let replyParent: PostRef | undefined;
  let quote: PostRef | undefined;
  try {
    if (options.replyRoot && options.replyParent) {
      replyRoot = options.replyRoot;
      replyParent = options.replyParent;
    } else if (mode === "reply") {
      if (!target) throw composeError("reply target is missing");
      const reply = await resolveReply(target);
      replyRoot = reply.root;
      replyParent = reply.parent;
    } else if (mode === "quote") {
      if (!target) throw composeError("quote target is missing");
      quote = postRef(target);
    }
    if (auth.status !== "ready" || auth.selection !== selection) {
      throw composeError("account changed");
    }
    const created = await invoke<PostRef>("create_post", {
      text: trimmed,
      replyRoot: replyRoot ?? null,
      replyParent: replyParent ?? null,
      quote: quote ?? null,
      images,
    });
    if (auth.status !== "ready" || auth.selection !== selection) {
      return created;
    }
    refreshAllTimelines();
    if (nav.view.kind === "thread" && threadState.uri) {
      void loadThread(threadState.uri, true);
    }
    if (nav.view.kind === "profile") {
      void loadProfile(nav.view.actor, true);
    }
    return created;
  } catch (error) {
    throw toAppError(error, "compose");
  }
}

export function clearCompose(): void {
  composeState.open = false;
  composeState.mode = "new";
  composeState.target = null;
}
