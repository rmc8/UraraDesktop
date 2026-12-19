import type { DeckColumnSettings, RepostHideLevel } from "$lib/domain/deckModel";
import type { TimelinePost } from "$lib/domain/post";

const REPOST_HIDE_PERCENT: Record<RepostHideLevel, number> = {
  all: 0,
  many: 25,
  soso: 50,
  less: 75,
  none: 100,
};

/** Stable per-post hash so probabilistic repost filtering does not flicker. */
export function postHashPercent(id: string): number {
  let hash = 2166136261;
  for (let index = 0; index < id.length; index += 1) {
    hash ^= id.charCodeAt(index);
    hash = Math.imul(hash, 16777619);
  }
  return (hash >>> 0) % 100;
}

function isQuotePost(post: TimelinePost): boolean {
  return post.embed?.kind === "record" || post.embed?.kind === "recordWithMedia";
}

/**
 * Apply per-column timeline filters (repost/reply volume, quotes, languages).
 * Legacy hideReplies/hideReposts booleans still apply for stored decks.
 */
export function filterColumnPosts(
  posts: TimelinePost[],
  settings: DeckColumnSettings | undefined,
  viewerDid: string | null,
): TimelinePost[] {
  if (!settings) return posts;
  const languages =
    settings.languageFilterEnabled === false
      ? []
      : (settings.languageFilter ?? "")
          .split(",")
          .map((item) => item.trim().toLowerCase())
          .filter(Boolean);
  const repostLevel = settings.hideRepost ?? (settings.hideReposts ? "none" : "all");
  const replyLevel = settings.hideReply ?? (settings.hideReplies ? "me" : "all");
  const hideRepostPercent = REPOST_HIDE_PERCENT[repostLevel];
  return posts.filter((post) => {
    if (post.isRepost && hideRepostPercent > 0) {
      if (
        hideRepostPercent >= 100 ||
        postHashPercent(post.id) < hideRepostPercent
      ) {
        return false;
      }
    }
    if (post.isReply && replyLevel !== "all") {
      const keepRepostedReply =
        Boolean(settings.showRepostedReply) && post.isRepost;
      if (!keepRepostedReply && post.replyParentDid) {
        const isMe = post.replyParentDid === viewerDid;
        if (replyLevel === "me" && !isMe) return false;
        if (
          replyLevel === "following" &&
          !isMe &&
          !post.replyParentFollowing
        ) {
          return false;
        }
      }
    }
    if (settings.hideQuote && isQuotePost(post)) return false;
    if (languages.length > 0) {
      const postLangs = (post.langs ?? []).map((lang) => lang.toLowerCase());
      if (
        postLangs.length > 0 &&
        !postLangs.some((lang) =>
          languages.some(
            (wanted) => lang === wanted || lang.startsWith(`${wanted}-`),
          ),
        )
      ) {
        return false;
      }
    }
    return true;
  });
}
