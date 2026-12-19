import {
  blockActor,
  muteActor,
} from "$lib/state/moderation.svelte";
import {
  bookmarkPost,
  deletePost as requestDeletePost,
  likePost,
  repostPost,
  unbookmarkPost,
  unlikePost,
  unrepostPost,
} from "$lib/api/postActions";
import { setPinnedPost } from "$lib/api/profile";
import { hidePost as requestHidePost } from "$lib/api/settings";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import { settingsState } from "$lib/state/settings.svelte";
import type { TimelinePost } from "$lib/domain/post";
import {
  profileState,
  removeActorFromProfile,
  removePostFromProfile,
  retryProfileTab,
} from "$lib/state/profile.svelte";
import { removeActorFromThread, removePostFromThread } from "$lib/state/thread.svelte";
import {
  removeActorFromTimelines,
  removePostFromBookmarks,
  removePostFromTimelines,
} from "$lib/state/timeline.svelte";

interface PostActionOverlay {
  liked?: boolean;
  likeUri?: string | null;
  reposted?: boolean;
  repostUri?: string | null;
  bookmarked?: boolean;
  pendingLike?: boolean;
  pendingRepost?: boolean;
  pendingBookmark?: boolean;
  pendingDelete?: boolean;
  pendingPin?: boolean;
  hidden?: boolean;
  error?: AppError | null;
}

export interface PostActionState {
  liked: boolean;
  likeUri: string | null;
  reposted: boolean;
  repostUri: string | null;
  bookmarked: boolean;
  pendingLike: boolean;
  pendingRepost: boolean;
  pendingBookmark: boolean;
  pendingDelete: boolean;
  pendingPin: boolean;
  hidden: boolean;
  error: AppError | null;
}

let overlays = $state<Record<string, PostActionOverlay>>({});

function update(id: string, patch: Partial<PostActionOverlay>): void {
  overlays[id] = { ...overlays[id], ...patch };
}

export function actionFor(post: TimelinePost): PostActionState {
  const overlay = overlays[post.id];
  return {
    liked: overlay?.liked ?? post.liked ?? false,
    likeUri:
      overlay?.likeUri !== undefined ? overlay.likeUri : (post.likeUri ?? null),
    reposted: overlay?.reposted ?? post.reposted ?? false,
    repostUri:
      overlay?.repostUri !== undefined
        ? overlay.repostUri
        : (post.repostUri ?? null),
    bookmarked: overlay?.bookmarked ?? post.bookmarked ?? false,
    pendingLike: overlay?.pendingLike ?? false,
    pendingRepost: overlay?.pendingRepost ?? false,
    pendingBookmark: overlay?.pendingBookmark ?? false,
    pendingDelete: overlay?.pendingDelete ?? false,
    pendingPin: overlay?.pendingPin ?? false,
    hidden: overlay?.hidden ?? false,
    error: overlay?.error ?? null,
  };
}

function canSync(
  post: TimelinePost,
): post is TimelinePost & { cid: string } {
  return isTauriRuntime() && auth.status === "ready" && Boolean(post.cid);
}

export async function hidePost(post: TimelinePost): Promise<void> {
  const current = actionFor(post);
  if (current.hidden) return;
  if (!isTauriRuntime() || auth.status !== "ready") {
    update(post.id, { hidden: true, error: null });
    return;
  }
  const selection = auth.selection;
  update(post.id, { hidden: true, error: null });
  try {
    const items = await requestHidePost(post.id);
    if (auth.selection !== selection) return;
    settingsState.hiddenPosts = items;
  } catch (error) {
    if (auth.selection !== selection) return;
    update(post.id, { hidden: false, error: toAppError(error, "postAction") });
  }
}

export async function toggleLike(post: TimelinePost): Promise<void> {
  const current = actionFor(post);
  if (current.pendingLike) return;
  const next = !current.liked;

  if (!canSync(post)) {
    update(post.id, { liked: next, error: null });
    return;
  }

  const selection = auth.selection;
  if (next) {
    update(post.id, { liked: true, pendingLike: true, error: null });
    try {
      const likeUri = await likePost(post.id, post.cid);
      if (auth.selection !== selection) return;
      update(post.id, { liked: true, likeUri, pendingLike: false });
    } catch (error) {
      if (auth.selection !== selection) return;
      update(post.id, {
        liked: current.liked,
        likeUri: current.likeUri,
        pendingLike: false,
        error: toAppError(error, "postAction"),
      });
    }
    return;
  }

  if (!current.likeUri) {
    update(post.id, {
      error: { code: "postAction", detail: "like record URI is missing" },
    });
    return;
  }
  update(post.id, { liked: false, pendingLike: true, error: null });
  try {
    await unlikePost(current.likeUri);
    if (auth.selection !== selection) return;
    update(post.id, { liked: false, likeUri: null, pendingLike: false });
  } catch (error) {
    if (auth.selection !== selection) return;
    update(post.id, {
      liked: current.liked,
      likeUri: current.likeUri,
      pendingLike: false,
      error: toAppError(error, "postAction"),
    });
  }
}

export async function toggleRepost(post: TimelinePost): Promise<void> {
  const current = actionFor(post);
  if (current.pendingRepost) return;
  const next = !current.reposted;

  if (!canSync(post)) {
    update(post.id, { reposted: next, error: null });
    return;
  }

  const selection = auth.selection;
  if (next) {
    update(post.id, { reposted: true, pendingRepost: true, error: null });
    try {
      const repostUri = await repostPost(post.id, post.cid);
      if (auth.selection !== selection) return;
      update(post.id, { reposted: true, repostUri, pendingRepost: false });
    } catch (error) {
      if (auth.selection !== selection) return;
      update(post.id, {
        reposted: current.reposted,
        repostUri: current.repostUri,
        pendingRepost: false,
        error: toAppError(error, "postAction"),
      });
    }
    return;
  }

  if (!current.repostUri) {
    update(post.id, {
      error: { code: "postAction", detail: "repost record URI is missing" },
    });
    return;
  }
  update(post.id, { reposted: false, pendingRepost: true, error: null });
  try {
    await unrepostPost(current.repostUri);
    if (auth.selection !== selection) return;
    update(post.id, { reposted: false, repostUri: null, pendingRepost: false });
  } catch (error) {
    if (auth.selection !== selection) return;
    update(post.id, {
      reposted: current.reposted,
      repostUri: current.repostUri,
      pendingRepost: false,
      error: toAppError(error, "postAction"),
    });
  }
}

export async function toggleBookmark(post: TimelinePost): Promise<void> {
  const current = actionFor(post);
  if (current.pendingBookmark) return;
  const next = !current.bookmarked;

  if (!canSync(post)) {
    update(post.id, { bookmarked: next, error: null });
    if (!next) removePostFromBookmarks(post.id);
    return;
  }

  const selection = auth.selection;
  update(post.id, { bookmarked: next, pendingBookmark: true, error: null });
  try {
    if (next) {
      await bookmarkPost(post.id, post.cid);
    } else {
      await unbookmarkPost(post.id);
    }
    if (auth.selection !== selection) return;
    update(post.id, { bookmarked: next, pendingBookmark: false });
    if (!next) removePostFromBookmarks(post.id);
  } catch (error) {
    if (auth.selection !== selection) return;
    update(post.id, {
      bookmarked: current.bookmarked,
      pendingBookmark: false,
      error: toAppError(error, "postAction"),
    });
  }
}

export async function deletePost(post: TimelinePost): Promise<void> {
  if (actionFor(post).pendingDelete) return;
  if (!isTauriRuntime() || auth.status !== "ready") {
    update(post.id, {
      error: { code: "postAction", detail: "not authenticated" },
    });
    return;
  }
  const selection = auth.selection;
  update(post.id, { pendingDelete: true, error: null });
  try {
    await requestDeletePost(post.id);
    if (auth.selection !== selection) return;
    removePostFromTimelines(post.id);
    removePostFromThread(post.id);
    removePostFromProfile(post.id);
    update(post.id, { pendingDelete: false });
  } catch (error) {
    if (auth.selection !== selection) return;
    update(post.id, {
      pendingDelete: false,
      error: toAppError(error, "postAction"),
    });
  }
}

export async function mutePostAuthor(post: TimelinePost): Promise<void> {
  const did = post.author.did;
  if (!did) return;
  if (!isTauriRuntime() || auth.status !== "ready") {
    update(post.id, { error: { code: "moderation", detail: "not authenticated" } });
    return;
  }
  try {
    await muteActor(did);
    update(post.id, { error: null });
  } catch (error) {
    update(post.id, { error: toAppError(error, "moderation") });
  }
}

export async function blockPostAuthor(post: TimelinePost): Promise<void> {
  const did = post.author.did;
  if (!did) return;
  if (!isTauriRuntime() || auth.status !== "ready") {
    update(post.id, { error: { code: "moderation", detail: "not authenticated" } });
    return;
  }
  try {
    await blockActor(did);
    removeActorFromTimelines(did);
    removeActorFromThread(did);
    removeActorFromProfile(did);
  } catch (error) {
    update(post.id, { error: toAppError(error, "moderation") });
  }
}

/** Pin or unpin the active account's post on its profile. */
export async function togglePinPost(post: TimelinePost): Promise<void> {
  if (
    !isTauriRuntime() ||
    auth.status !== "ready" ||
    !post.cid ||
    !post.author.did
  ) {
    return;
  }
  const myDid = auth.account?.did;
  if (!myDid || post.author.did !== myDid) return;
  const current = actionFor(post);
  if (current.pendingPin) return;
  const selection = auth.selection;
  const currentlyPinned =
    profileState.profile?.did === post.author.did &&
    profileState.profile.pinnedPost === post.id;
  update(post.id, { pendingPin: true, error: null });
  try {
    const pinned = await setPinnedPost(currentlyPinned ? null : post.id);
    if (auth.status !== "ready" || auth.selection !== selection) return;
    if (profileState.profile?.did === post.author.did) {
      profileState.profile = { ...profileState.profile, pinnedPost: pinned };
    }
    if (profileState.actor === post.author.did) {
      void retryProfileTab();
    }
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      update(post.id, { error: toAppError(error, "profile") });
    }
  } finally {
    update(post.id, { pendingPin: false });
  }
}

export function clearPostActions(): void {
  overlays = {};
}
