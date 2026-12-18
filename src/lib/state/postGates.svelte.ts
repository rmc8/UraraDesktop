import {
  getPostGates,
  updatePostGates,
} from "$lib/api/postActions";
import { toAppError } from "$lib/domain/errors";
import type { TimelinePost } from "$lib/domain/post";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";

export type PostGatesStatus = "idle" | "loading" | "ready" | "error";

export const postGatesUi = $state<{
  post: TimelinePost | null;
  status: PostGatesStatus;
  replyRestriction: string;
  allowQuotes: boolean;
  saving: boolean;
  error: string;
}>({
  post: null,
  status: "idle",
  replyRestriction: "everyone",
  allowQuotes: true,
  saving: false,
  error: "",
});

export async function loadPostGates(): Promise<void> {
  const post = postGatesUi.post;
  if (!post) return;
  postGatesUi.status = "loading";
  postGatesUi.error = "";
  try {
    const gates = await getPostGates(post.id);
    if (postGatesUi.post?.id !== post.id) return;
    postGatesUi.replyRestriction = gates.replyRestriction;
    postGatesUi.allowQuotes = gates.allowQuotes;
    postGatesUi.status = "ready";
  } catch (error) {
    if (postGatesUi.post?.id !== post.id) return;
    postGatesUi.error = toAppError(error, "postAction").detail ?? "";
    postGatesUi.status = "error";
  }
}

export function openPostGates(post: TimelinePost): void {
  postGatesUi.post = post;
  postGatesUi.status = "loading";
  postGatesUi.replyRestriction = "everyone";
  postGatesUi.allowQuotes = true;
  postGatesUi.saving = false;
  postGatesUi.error = "";
  if (!isTauriRuntime() || auth.status !== "ready") {
    postGatesUi.status = "error";
    postGatesUi.error = "not authenticated";
    return;
  }
  void loadPostGates();
}

export function closePostGates(): void {
  if (postGatesUi.saving) return;
  postGatesUi.post = null;
  postGatesUi.status = "idle";
  postGatesUi.error = "";
}

export async function savePostGates(
  replyRestriction: string,
  allowQuotes: boolean,
): Promise<boolean> {
  const post = postGatesUi.post;
  if (!post || postGatesUi.saving) return false;
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;
  postGatesUi.saving = true;
  postGatesUi.error = "";
  try {
    const updated = await updatePostGates(
      post.id,
      replyRestriction,
      allowQuotes,
    );
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    postGatesUi.replyRestriction = updated.replyRestriction;
    postGatesUi.allowQuotes = updated.allowQuotes;
    postGatesUi.post = null;
    postGatesUi.status = "idle";
    return true;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      postGatesUi.error = toAppError(error, "postAction").detail ?? "";
    }
    return false;
  } finally {
    postGatesUi.saving = false;
  }
}
