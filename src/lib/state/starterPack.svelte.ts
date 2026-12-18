import {
  followStarterPack,
  getStarterPack,
  searchStarterPacks as requestSearchStarterPacks,
} from "$lib/api/discovery";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import type {
  FollowStarterPackResult,
  StarterPackDetail,
  StarterPackSummary,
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

export const starterPackSearchState = $state<{
  query: string;
  status: "idle" | "loading" | "ready" | "error";
  packs: StarterPackSummary[];
  error: AppError | null;
}>({
  query: "",
  status: "idle",
  packs: [],
  error: null,
});

let searchToken = 0;

/** Search starter packs by text. */
export async function searchStarterPacks(query: string): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const trimmed = query.trim();
  starterPackSearchState.query = query;
  if (!trimmed) {
    searchToken += 1;
    starterPackSearchState.status = "idle";
    starterPackSearchState.packs = [];
    starterPackSearchState.error = null;
    return;
  }
  const token = ++searchToken;
  const selection = auth.selection;
  starterPackSearchState.status = "loading";
  starterPackSearchState.error = null;
  try {
    const packs = await requestSearchStarterPacks(trimmed);
    if (
      token !== searchToken ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    starterPackSearchState.packs = packs;
    starterPackSearchState.status = "ready";
  } catch (error) {
    if (
      token !== searchToken ||
      auth.status !== "ready" ||
      auth.selection !== selection
    ) {
      return;
    }
    starterPackSearchState.error = toAppError(error, "timeline");
    starterPackSearchState.status = "error";
  }
}

export function clearStarterPackSearch(): void {
  searchToken += 1;
  starterPackSearchState.query = "";
  starterPackSearchState.status = "idle";
  starterPackSearchState.packs = [];
  starterPackSearchState.error = null;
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
