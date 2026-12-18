import type { TimelinePost } from "$lib/domain/post";

/** How long after posting the edit window stays open in the UI. */
export const POST_EDIT_WINDOW_MS = 5 * 60_000;

/** Whether a post can be edited: own post, not yet edited, inside the window. */
export function canEditPost(
  post: Pick<TimelinePost, "author" | "createdAt" | "editedAt" | "isRepost">,
  myDid: string | undefined,
  now: number = Date.now(),
): boolean {
  if (!myDid || post.author.did !== myDid) return false;
  if (post.editedAt) return false;
  if (post.isRepost) return false;
  const createdAt = new Date(post.createdAt).getTime();
  if (Number.isNaN(createdAt)) return true;
  return Math.max(0, createdAt + POST_EDIT_WINDOW_MS - now) > 0;
}
