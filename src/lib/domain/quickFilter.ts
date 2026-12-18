import type { TimelinePost } from "$lib/domain/post";

export type QuickFilterId =
  | "media"
  | "hideReposts"
  | "hideReplies"
  | "japanese";

export const QUICK_FILTERS: { id: QuickFilterId; labelKey: string }[] = [
  { id: "media", labelKey: "quickFilter.media" },
  { id: "hideReposts", labelKey: "quickFilter.hideReposts" },
  { id: "hideReplies", labelKey: "quickFilter.hideReplies" },
  { id: "japanese", labelKey: "quickFilter.japanese" },
];

const JAPANESE_TEXT = /[\u3040-\u30ff\u3400-\u4dbf\u4e00-\u9fff]/;

export function isQuickFilterId(value: string): value is QuickFilterId {
  return QUICK_FILTERS.some((item) => item.id === value);
}

function hasMedia(post: TimelinePost): boolean {
  const embed = post.embed;
  if (!embed) return false;
  if (embed.kind === "images" || embed.kind === "video") return true;
  if (embed.kind === "recordWithMedia") {
    return embed.media.kind === "images" || embed.media.kind === "video";
  }
  return false;
}

function isJapanese(post: TimelinePost): boolean {
  if (post.langs && post.langs.length > 0) {
    return post.langs.some((lang) =>
      lang.toLocaleLowerCase().startsWith("ja"),
    );
  }
  return JAPANESE_TEXT.test(post.text);
}

/** Whether a post passes every active quick filter. */
export function passesQuickFilters(
  post: TimelinePost,
  active: readonly QuickFilterId[],
): boolean {
  if (active.length === 0) return true;
  if (active.includes("media") && !hasMedia(post)) return false;
  if (active.includes("hideReposts") && post.isRepost) return false;
  if (active.includes("hideReplies") && post.isReply) return false;
  if (active.includes("japanese") && !isJapanese(post)) return false;
  return true;
}
