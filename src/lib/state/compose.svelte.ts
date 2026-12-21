import { createPost } from "$lib/api/compose";
import { getPostThread } from "$lib/api/thread";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import {
  pollEndsAt,
  type ComposeExternal,
  type ComposeImage,
  type ComposeMode,
  type CreatedPost,
  type PostRef,
  type PublishOptions,
} from "$lib/domain/composeModel";
import { toAppError, type AppError } from "$lib/domain/errors";
import { nav } from "$lib/state/navigation.svelte";
import {
  initialFor,
  toneFor,
  type ExternalEmbed,
  type ImagesEmbed,
  type PostAuthor,
  type PostEmbed,
  type QuotedPost,
  type TimelinePost,
} from "$lib/domain/post";
import { t } from "$lib/state/i18n.svelte";
import { loadProfile } from "$lib/state/profile.svelte";
import { loadThread, threadState } from "$lib/state/thread.svelte";
import {
  insertOptimisticPost,
  refreshAllTimelines,
} from "$lib/state/timeline.svelte";

export type {
  ComposeImage,
  ComposeMode,
  PostRef,
  PublishOptions,
} from "$lib/domain/composeModel";

export interface ComposePrefill {
  id: number;
  text: string;
}

export const composeState = $state<{
  open: boolean;
  mode: ComposeMode;
  target: TimelinePost | null;
  prefill: ComposePrefill | null;
}>({
  open: false,
  mode: "new",
  target: null,
  prefill: null,
});

let prefillSeq = 0;

export function openComposer(prefill?: string): void {
  composeState.mode = "new";
  composeState.target = null;
  const text = prefill?.trim();
  composeState.prefill = text ? { id: ++prefillSeq, text } : null;
  composeState.open = true;
}

export function openReply(post: TimelinePost): void {
  if (post.replyDisabled) return;
  composeState.mode = "reply";
  composeState.target = post;
  composeState.prefill = null;
  composeState.open = true;
}

export function openQuote(post: TimelinePost): void {
  composeState.mode = "quote";
  composeState.target = post;
  composeState.prefill = null;
  composeState.open = true;
}

export function closeComposer(): void {
  composeState.open = false;
}

/** Keep an open reply/quote target in sync when its post is edited. */
export function updateComposeTargetPost(
  uri: string,
  patch: Partial<TimelinePost>,
): void {
  const target = composeState.target;
  if (target && target.id === uri) {
    composeState.target = { ...target, ...patch };
  }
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

function buildOptimisticPollEmbed(
  pollUrl: string,
  options: string[],
  quoteTarget: TimelinePost | null,
): PostEmbed {
  const external: ExternalEmbed = {
    kind: "external",
    uri: pollUrl,
    title: `${t("poll.title")}: ${options.slice(0, 2).join(" / ")}`,
    description: `${options.join(" / ")}\nPowered by TOKIMEKI`,
    source: "poll.tokimeki.tech",
    readingTimeMinutes: null,
    thumb: null,
    article: false,
    standardSite: null,
  };
  if (quoteTarget) {
    return {
      kind: "recordWithMedia",
      record: quotedFromPost(quoteTarget),
      media: external,
    };
  }
  return external;
}

function buildOptimisticEmbed(
  images: ComposeImage[],
  quoteTarget: TimelinePost | null,
  pollUrl?: string | null,
  pollOptions: string[] = [],
  external: ComposeExternal | undefined = undefined,
): PostEmbed | null {
  if (pollUrl) {
    return buildOptimisticPollEmbed(pollUrl, pollOptions, quoteTarget);
  }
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
  const externalEmbed: ExternalEmbed | null = external
    ? {
        kind: "external",
        uri: external.uri,
        title: external.title || external.uri,
        description: external.description,
        source: null,
        readingTimeMinutes: null,
        thumb: external.thumbUrl ?? null,
        article: false,
        standardSite: null,
      }
    : null;
  const quoted = quoteTarget ? quotedFromPost(quoteTarget) : null;
  const mediaEmbed = imageEmbed ?? externalEmbed;
  if (quoted && mediaEmbed) {
    return { kind: "recordWithMedia", record: quoted, media: mediaEmbed };
  }
  if (quoted) return { kind: "record", record: quoted };
  return mediaEmbed;
}

async function resolveReply(
  post: TimelinePost,
): Promise<{ root: PostRef; parent: PostRef }> {
  const view = await getPostThread(post.id);
  const rootPost = view.parents[0] ?? view.focus;
  return { root: postRef(rootPost), parent: postRef(view.focus) };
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
): Promise<CreatedPost> {
  if (!isTauriRuntime() || auth.status !== "ready") {
    throw composeError("not authenticated");
  }
  const trimmed = text.trim();
  const images = options.images ?? [];
  if (
    mode !== "quote" &&
    !trimmed &&
    images.length === 0 &&
    !options.video &&
    !options.external &&
    !options.poll
  ) {
    throw { code: "composeEmpty" } satisfies AppError;
  }

  const selection = auth.selection;
  const poll = options.poll
    ? {
        options: options.poll.options
          .map((option) => option.trim())
          .filter(Boolean),
        endsAt: pollEndsAt(options.poll.duration),
      }
    : undefined;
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
    const created = await createPost({
      text: trimmed,
      replyRoot: replyRoot ?? null,
      replyParent: replyParent ?? null,
      quote: quote ?? null,
      images,
      video: options.video,
      external: options.external,
      poll,
      langs: options.langs && options.langs.length > 0 ? options.langs : undefined,
      replyRestriction: options.replyRestriction,
      allowQuotes: options.allowQuotes,
      selfLabels:
        options.selfLabels && options.selfLabels.length > 0
          ? options.selfLabels
          : undefined,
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
      langs: options.langs,
      facets: null,
      embed: buildOptimisticEmbed(
        images,
        mode === "quote" ? target : null,
        created.pollUrl,
        poll?.options ?? [],
        options.external,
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
  composeState.prefill = null;
}
