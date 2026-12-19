import type { TimelinePost } from "$lib/domain/post";

/**
 * Whether a post is a reply to an account the viewer does not follow.
 * The viewer's own replies and replies to the viewer stay visible.
 */
export function isReplyToUnfollowed(
  post: TimelinePost,
  viewerDid: string | null,
): boolean {
  if (!post.isReply || !viewerDid) return false;
  const parentDid = post.replyParentDid;
  if (!parentDid) return false;
  if (parentDid === viewerDid) return false;
  if (post.author.did === viewerDid) return false;
  return !post.replyParentFollowing;
}

/**
 * Hide replies to unfollowed accounts when enabled. Posts without reply
 * parent context are kept because the relationship cannot be verified.
 */
export function filterUnfollowedReplies(
  posts: readonly TimelinePost[],
  viewerDid: string | null,
  enabled: boolean,
): TimelinePost[] {
  if (!enabled) return [...posts];
  return posts.filter((post) => !isReplyToUnfollowed(post, viewerDid));
}
