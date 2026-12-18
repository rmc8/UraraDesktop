import {
  blockActor as requestBlockActor,
  listBlocks,
  listMutes,
  muteActor as requestMuteActor,
  unblockActor as requestUnblockActor,
  unmuteActor as requestUnmuteActor,
} from "$lib/api/moderation";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import type {
  BlockedActor,
  ModerationActor,
} from "$lib/domain/moderationModel";

export type {
  BlockedActor,
  ModerationActor,
} from "$lib/domain/moderationModel";

export const moderationUi = $state<{
  open: boolean;
  loading: boolean;
  mutes: ModerationActor[];
  blocks: BlockedActor[];
  error: AppError | null;
}>({
  open: false,
  loading: false,
  mutes: [],
  blocks: [],
  error: null,
});

function moderationError(detail: string): AppError {
  return { code: "moderation", detail };
}

function ensureReady(): void {
  if (!isTauriRuntime() || auth.status !== "ready") {
    throw moderationError("not authenticated");
  }
}

export function openModerationSettings(): void {
  moderationUi.open = true;
  void loadModerationLists();
}

export async function loadModerationLists(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  moderationUi.loading = true;
  moderationUi.error = null;
  try {
    const [mutes, blocks] = await Promise.all([listMutes(), listBlocks()]);
    moderationUi.mutes = Array.isArray(mutes) ? mutes : [];
    moderationUi.blocks = Array.isArray(blocks) ? blocks : [];
  } catch (error) {
    moderationUi.error = toAppError(error, "moderation");
  } finally {
    moderationUi.loading = false;
  }
}

export async function muteActor(actor: string): Promise<void> {
  ensureReady();
  await requestMuteActor(actor);
}

export async function unmuteActor(actor: string): Promise<void> {
  ensureReady();
  await requestUnmuteActor(actor);
}

export async function blockActor(did: string): Promise<string> {
  ensureReady();
  return requestBlockActor(did);
}

export async function unblockActor(blockUri: string): Promise<void> {
  ensureReady();
  await requestUnblockActor(blockUri);
}
