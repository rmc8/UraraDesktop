import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import { nav } from "$lib/state/navigation.svelte";
import {
  initialFor,
  toneFor,
  type ImagesEmbed,
  type PostAuthor,
  type PostEmbed,
  type QuotedPost,
  type TimelinePost,
} from "$lib/domain/post";
import { loadProfile } from "$lib/state/profile.svelte";
import { loadThread, threadState } from "$lib/state/thread.svelte";
import {
  insertOptimisticPost,
  refreshAllTimelines,
} from "$lib/state/timeline.svelte";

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

function optimisticAuthor(): PostAuthor {
  const account = auth.account;
  const name = account?.displayName?.trim() || account?.handle || "You";
  return {
    did: account?.did,
    name,
    handle: account?.handle ?? "",
    avatar: account?.avatar ?? null,
    initial: initialFor(name),
    tone: toneFor(account?.did ?? name),
  };
}

function quotedFromPost(post: TimelinePost): QuotedPost {
  const embed = post.embed;
  const media =
    embed &&
    (embed.kind === "external" ||
      embed.kind === "images" ||
      embed.kind === "video")
      ? embed
      : null;
  return {
    uri: post.id,
    author: post.author,
    text: post.text,
    facets: post.facets ?? null,
    createdAt: post.createdAt,
    media,
  };
}

function buildOptimisticEmbed(
  images: ComposeImage[],
  quoteTarget: TimelinePost | null,
): PostEmbed | null {
  const imageEmbed: ImagesEmbed | null =
    images.length > 0
      ? {
          kind: "images",
          images: images.map((image) => ({
            url: `data:${image.mimeType};base64,${image.data}`,
            alt: image.alt,
            width: image.width ?? null,
            height: image.height ?? null,
          })),
        }
      : null;
  const quoted = quoteTarget ? quotedFromPost(quoteTarget) : null;
  if (quoted && imageEmbed) {
    return { kind: "recordWithMedia", record: quoted, media: imageEmbed };
  }
  if (quoted) return { kind: "record", record: quoted };
  return imageEmbed;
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
    insertOptimisticPost({
      id: created.uri,
      cid: created.cid,
      author: optimisticAuthor(),
      createdAt: new Date().toISOString(),
      text: trimmed,
      via: "Urara Desktop",
      facets: null,
      embed: buildOptimisticEmbed(
        images,
        mode === "quote" ? target : null,
      ),
      stats: { replies: 0, reposts: 0, likes: 0 },
      isReply: Boolean(replyRoot && replyParent) || undefined,
      optimistic: true,
    });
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
