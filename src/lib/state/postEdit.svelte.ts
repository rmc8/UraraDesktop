import {
  editPost as requestEditPost,
  getPostVersions,
} from "$lib/api/postActions";
import { toAppError } from "$lib/domain/errors";
import { mapWirePost } from "$lib/domain/feedWire";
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

export const postEditUi = $state<{
  editing: TimelinePost | null;
  saving: boolean;
  error: string;
  historyUri: string | null;
  historyPosts: TimelinePost[];
  historyStatus: "idle" | "loading" | "ready" | "error";
  historyError: string;
}>({
  editing: null,
  saving: false,
  error: "",
  historyUri: null,
  historyPosts: [],
  historyStatus: "idle",
  historyError: "",
});

export function openEditPost(post: TimelinePost): void {
  postEditUi.editing = post;
  postEditUi.saving = false;
  postEditUi.error = "";
}

export function closeEditPost(): void {
  if (postEditUi.saving) return;
  postEditUi.editing = null;
  postEditUi.error = "";
}

export async function savePostEdit(
  post: TimelinePost,
  text: string,
  langs: string[],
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
    const edited = await requestEditPost(post.id, trimmed, normalizedLangs);
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    postEditUi.editing = null;
    const patch = {
      cid: edited.cid,
      text: trimmed,
      langs: normalizedLangs.length > 0 ? normalizedLangs : null,
      facets: null,
      editedAt: new Date().toISOString(),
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
