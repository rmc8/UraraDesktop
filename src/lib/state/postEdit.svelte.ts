import {
  editPost as requestEditPost,
  getPostEditTarget,
  getPostVersions,
  type PostEditTarget,
} from "$lib/api/postActions";
import { getProfile } from "$lib/api/profile";
import { toAppError } from "$lib/domain/errors";
import { mapWirePost } from "$lib/domain/feedWire";
import {
  accountEditWaitDays,
  editTimeRemaining,
} from "$lib/domain/postEdit";
import type { TimelinePost } from "$lib/domain/post";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { updateComposeTargetPost } from "$lib/state/compose.svelte";
import {
  profileState,
  retryProfileTab,
  updatePostInProfiles,
} from "$lib/state/profile.svelte";
import { updatePostInSearch } from "$lib/state/search.svelte";
import {
  loadThread,
  threadState,
  updatePostInThreads,
} from "$lib/state/thread.svelte";
import {
  refreshAllTimelines,
  updatePostInTimelines,
} from "$lib/state/timeline.svelte";

export type PostEditBlockedReason = "expired" | "accountTooNew" | "changed";

export const postEditUi = $state<{
  editing: TimelinePost | null;
  checking: boolean;
  blocked: PostEditBlockedReason | null;
  waitDays: number;
  target: PostEditTarget | null;
  saving: boolean;
  error: string;
  historyUri: string | null;
  historyPosts: TimelinePost[];
  historyStatus: "idle" | "loading" | "ready" | "error";
  historyError: string;
}>({
  editing: null,
  checking: false,
  blocked: null,
  waitDays: 0,
  target: null,
  saving: false,
  error: "",
  historyUri: null,
  historyPosts: [],
  historyStatus: "idle",
  historyError: "",
});

let editToken = 0;

export async function openEditPost(post: TimelinePost): Promise<void> {
  const token = ++editToken;
  postEditUi.editing = post;
  postEditUi.checking = true;
  postEditUi.blocked = null;
  postEditUi.waitDays = 0;
  postEditUi.target = null;
  postEditUi.saving = false;
  postEditUi.error = "";
  if (!isTauriRuntime() || auth.status !== "ready") {
    postEditUi.checking = false;
    postEditUi.error = "not authenticated";
    return;
  }
  if (editTimeRemaining(post) <= 0) {
    postEditUi.checking = false;
    postEditUi.blocked = "expired";
    return;
  }
  try {
    const [target, profile] = await Promise.all([
      getPostEditTarget(post.id),
      post.author.did
        ? getProfile(post.author.did).catch(() => null)
        : Promise.resolve(null),
    ]);
    if (token !== editToken || postEditUi.editing?.id !== post.id) return;
    const waitDays = accountEditWaitDays(profile?.createdAt);
    if (waitDays > 0) {
      postEditUi.waitDays = waitDays;
      postEditUi.blocked = "accountTooNew";
    } else if (post.cid && target.cid !== post.cid) {
      postEditUi.blocked = "changed";
    }
    postEditUi.target = target;
  } catch (error) {
    if (token !== editToken) return;
    postEditUi.error = toAppError(error, "postAction").detail ?? "";
  } finally {
    if (token === editToken) postEditUi.checking = false;
  }
}

export function closeEditPost(): void {
  if (postEditUi.saving) return;
  editToken += 1;
  postEditUi.editing = null;
  postEditUi.checking = false;
  postEditUi.blocked = null;
  postEditUi.waitDays = 0;
  postEditUi.target = null;
  postEditUi.error = "";
}

export async function savePostEdit(
  post: TimelinePost,
  text: string,
  langs: string[],
  alts: string[],
  selfLabels: string[],
): Promise<boolean> {
  if (postEditUi.saving) return false;
  if (!isTauriRuntime() || auth.status !== "ready") {
    postEditUi.error = "not authenticated";
    return false;
  }
  const selection = auth.selection;
  postEditUi.saving = true;
  postEditUi.error = "";
  try {
    const trimmed = text.trim();
    const normalizedLangs = langs.map((lang) => lang.trim()).filter(Boolean);
    const normalizedLabels = selfLabels
      .map((label) => label.trim())
      .filter(Boolean);
    const edited = await requestEditPost(
      post.id,
      trimmed,
      normalizedLangs,
      alts,
      normalizedLabels,
    );
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    const mergedLabels = Array.from(
      new Set([
        ...(post.labels ?? []),
        ...(postEditUi.target?.labels ?? []),
        ...normalizedLabels,
      ]),
    );
    postEditUi.editing = null;
    postEditUi.target = null;
    postEditUi.blocked = null;
    const patch = {
      cid: edited.cid,
      text: trimmed,
      langs: normalizedLangs.length > 0 ? normalizedLangs : null,
      facets: null,
      editedAt: new Date().toISOString(),
      labels: mergedLabels,
    };
    updatePostInTimelines(post.id, patch);
    updatePostInProfiles(post.id, patch);
    updatePostInThreads(post.id, patch);
    updatePostInSearch(post.id, patch);
    updateComposeTargetPost(post.id, patch);
    refreshAllTimelines();
    if (profileState.actor === post.author.did) void retryProfileTab();
    if (threadState.uri) void loadThread(threadState.uri, true);
    return true;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      postEditUi.error = toAppError(error, "postAction").detail ?? "";
    }
    return false;
  } finally {
    postEditUi.saving = false;
  }
}

export async function openPostHistory(post: TimelinePost): Promise<void> {
  postEditUi.historyUri = post.id;
  postEditUi.historyPosts = [];
  postEditUi.historyError = "";
  postEditUi.historyStatus = "loading";
  try {
    const versions = await getPostVersions(post.id);
    if (postEditUi.historyUri !== post.id) return;
    postEditUi.historyPosts = versions.map(mapWirePost);
    postEditUi.historyStatus = "ready";
  } catch (error) {
    if (postEditUi.historyUri !== post.id) return;
    postEditUi.historyError = toAppError(error, "timeline").detail ?? "";
    postEditUi.historyStatus = "error";
  }
}

export function closePostHistory(): void {
  postEditUi.historyUri = null;
  postEditUi.historyPosts = [];
  postEditUi.historyStatus = "idle";
  postEditUi.historyError = "";
}
