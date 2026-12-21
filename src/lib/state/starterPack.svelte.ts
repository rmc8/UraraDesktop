import {
  createStarterPack as requestCreateStarterPack,
  deleteStarterPack as requestDeleteStarterPack,
  followStarterPack,
  getStarterPack,
  searchStarterPacks as requestSearchStarterPacks,
} from "$lib/api/discovery";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import type {
  CreatedStarterPack,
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
  deleting: boolean;
  deleteError: AppError | null;
}>({
  uri: null,
  status: "idle",
  detail: null,
  error: null,
  following: false,
  followResult: null,
  followError: null,
  deleting: false,
  deleteError: null,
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
  starterPackState.deleting = false;
  starterPackState.deleteError = null;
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

/** Delete a starter pack owned by the active account. */
export async function deleteStarterPack(uri: string): Promise<boolean> {
  if (
    !isTauriRuntime() ||
    auth.status !== "ready" ||
    starterPackState.deleting
  ) {
    return false;
  }
  const selection = auth.selection;
  starterPackState.deleting = true;
  starterPackState.deleteError = null;
  try {
    await requestDeleteStarterPack(uri);
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    return true;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      starterPackState.deleteError = toAppError(error, "timeline");
    }
    return false;
  } finally {
    starterPackState.deleting = false;
  }
}

export const starterPackCreateUi = $state<{
  open: boolean;
  saving: boolean;
  error: AppError | null;
  created: CreatedStarterPack | null;
}>({
  open: false,
  saving: false,
  error: null,
  created: null,
});

export function openCreateStarterPack(): void {
  starterPackCreateUi.open = true;
  starterPackCreateUi.error = null;
  starterPackCreateUi.created = null;
}

export function closeCreateStarterPack(): void {
  starterPackCreateUi.open = false;
}

export async function createStarterPack(
  name: string,
  description: string,
  members: string[],
): Promise<void> {
  if (
    !isTauriRuntime() ||
    auth.status !== "ready" ||
    starterPackCreateUi.saving
  ) {
    return;
  }
  const selection = auth.selection;
  starterPackCreateUi.saving = true;
  starterPackCreateUi.error = null;
  starterPackCreateUi.created = null;
  try {
    const created = await requestCreateStarterPack(
      name.trim(),
      description.trim(),
      members.map((member) => member.trim()).filter(Boolean),
    );
    if (auth.status !== "ready" || auth.selection !== selection) return;
    starterPackCreateUi.created = created;
  } catch (error) {
    if (auth.selection === selection) {
      starterPackCreateUi.error = toAppError(error, "timeline");
    }
  } finally {
    starterPackCreateUi.saving = false;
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
  starterPackState.deleting = false;
  starterPackState.deleteError = null;
}
