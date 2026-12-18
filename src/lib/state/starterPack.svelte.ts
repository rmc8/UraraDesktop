import { followStarterPack, getStarterPack } from "$lib/api/discovery";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import type {
  FollowStarterPackResult,
  StarterPackDetail,
} from "$lib/domain/discoveryModel";

export const starterPackState = $state<{
  uri: string | null;
  status: "idle" | "loading" | "ready" | "error";
  detail: StarterPackDetail | null;
  error: AppError | null;
  following: boolean;
  followResult: FollowStarterPackResult | null;
  followError: AppError | null;
}>({
  uri: null,
  status: "idle",
  detail: null,
  error: null,
  following: false,
  followResult: null,
  followError: null,
});

/** Load a starter pack page by AT-URI. */
export async function loadStarterPack(
  uri: string,
  force = false,
): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (!force && starterPackState.uri === uri && starterPackState.status === "ready") {
    return;
  }
  if (starterPackState.uri === uri && starterPackState.status === "loading") {
    return;
  }
  const selection = auth.selection;
  starterPackState.uri = uri;
  starterPackState.status = "loading";
  starterPackState.detail = null;
  starterPackState.error = null;
  starterPackState.followResult = null;
  starterPackState.followError = null;
  try {
    const detail = await getStarterPack(uri);
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      starterPackState.uri !== uri
    ) {
      return;
    }
    starterPackState.detail = detail;
    starterPackState.status = "ready";
  } catch (error) {
    if (
      auth.status === "ready" &&
      auth.selection === selection &&
      starterPackState.uri === uri
    ) {
      starterPackState.error = toAppError(error, "timeline");
      starterPackState.status = "error";
    }
  }
}

/** Follow every member of the loaded starter pack. */
export async function followAllStarterPack(uri: string): Promise<void> {
  if (
    !isTauriRuntime() ||
    auth.status !== "ready" ||
    starterPackState.following
  ) {
    return;
  }
  const selection = auth.selection;
  starterPackState.following = true;
  starterPackState.followError = null;
  starterPackState.followResult = null;
  try {
    const result = await followStarterPack(uri);
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      starterPackState.uri !== uri
    ) {
      return;
    }
    starterPackState.followResult = result;
  } catch (error) {
    if (
      auth.status === "ready" &&
      auth.selection === selection &&
      starterPackState.uri === uri
    ) {
      starterPackState.followError = toAppError(error, "follow");
    }
  } finally {
    if (starterPackState.uri === uri) starterPackState.following = false;
  }
}

export function clearStarterPack(): void {
  starterPackState.uri = null;
  starterPackState.status = "idle";
  starterPackState.detail = null;
  starterPackState.error = null;
  starterPackState.following = false;
  starterPackState.followResult = null;
  starterPackState.followError = null;
}
