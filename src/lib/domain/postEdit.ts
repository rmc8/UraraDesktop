import type { PostEmbed, TimelinePost } from "$lib/domain/post";

/** How long after posting the edit window stays open in the UI. */
export const POST_EDIT_WINDOW_MS = 5 * 60_000;

/** Accounts younger than this cannot edit posts yet. */
export const MIN_ACCOUNT_AGE_MS = 7 * 24 * 60 * 60_000;

const DAY_MS = 24 * 60 * 60_000;

function editReferenceTime(post: Pick<TimelinePost, "indexedAt" | "createdAt">): string {
  return post.indexedAt || post.createdAt;
}

/** Milliseconds left in the edit window, counted from when the AppView indexed the post. */
export function editTimeRemaining(
  post: Pick<TimelinePost, "indexedAt" | "createdAt">,
  now: number = Date.now(),
): number {
  const postedAt = new Date(editReferenceTime(post)).getTime();
  if (Number.isNaN(postedAt)) {
    return 0;
  }
  return Math.max(0, postedAt + POST_EDIT_WINDOW_MS - now);
}

/** Format the remaining edit window as `M:SS`. */
export function formatEditRemaining(ms: number): string {
  const totalSeconds = Math.max(0, Math.ceil(ms / 1000));
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${minutes}:${String(seconds).padStart(2, "0")}`;
}

/** Days an account must still wait before it can edit posts (0 when eligible). */
export function accountEditWaitDays(
  accountCreatedAt: string | null | undefined,
  now: number = Date.now(),
): number {
  if (!accountCreatedAt) return 0;
  const createdAt = new Date(accountCreatedAt).getTime();
  if (Number.isNaN(createdAt)) return 0;
  const remaining = createdAt + MIN_ACCOUNT_AGE_MS - now;
  return remaining > 0 ? Math.ceil(remaining / DAY_MS) : 0;
}

/** Whether a post can be edited: own post, not yet edited, inside the window. */
export function canEditPost(
  post: Pick<
    TimelinePost,
    "author" | "createdAt" | "indexedAt" | "editedAt" | "isRepost" | "optimistic"
  >,
  myDid: string | undefined,
  now: number = Date.now(),
): boolean {
  if (!myDid || post.author.did !== myDid) return false;
  if (post.editedAt) return false;
  if (post.isRepost || post.optimistic) return false;
  if (Number.isNaN(new Date(editReferenceTime(post)).getTime())) return true;
  return editTimeRemaining(post, now) > 0;
}

/** Image ALT texts from an image-bearing embed, or null when it has none. */
export function imageAltTexts(embed: PostEmbed | null | undefined): string[] | null {
  if (!embed) return null;
  const media = embed.kind === "recordWithMedia" ? embed.media : embed;
  if (media.kind === "images") {
    return media.images.map((image) => image.alt ?? "");
  }
  if (media.kind === "video") {
    return [media.alt ?? ""];
  }
  return null;
}

/** Media embed inside a post embed (unwrapping record-with-media). */
export function mediaEmbed(embed: PostEmbed | null | undefined): PostEmbed | null {
  if (!embed) return null;
  return embed.kind === "recordWithMedia" ? embed.media : embed;
}
