import {
  blockActor as requestBlockActor,
  listBlocks,
  listMutes,
  listSubscribedLabelers,
  muteActor as requestMuteActor,
  subscribeLabeler as requestSubscribeLabeler,
  unblockActor as requestUnblockActor,
  unmuteActor as requestUnmuteActor,
  unsubscribeLabeler as requestUnsubscribeLabeler,
} from "$lib/api/moderation";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import type {
  BlockedActor,
  LabelerSummary,
  ModerationActor,
} from "$lib/domain/moderationModel";

export type {
  BlockedActor,
  LabelerSummary,
  ModerationActor,
} from "$lib/domain/moderationModel";

export const moderationUi = $state<{
  loading: boolean;
  mutes: ModerationActor[];
  blocks: BlockedActor[];
  labelers: LabelerSummary[];
  error: AppError | null;
}>({
  loading: false,
  mutes: [],
  blocks: [],
  labelers: [],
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

export async function loadModerationLists(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  moderationUi.loading = true;
  moderationUi.error = null;
  try {
    const [mutes, blocks, labelers] = await Promise.all([
      listMutes(),
      listBlocks(),
      listSubscribedLabelers(),
    ]);
    moderationUi.mutes = Array.isArray(mutes) ? mutes : [];
    moderationUi.blocks = Array.isArray(blocks) ? blocks : [];
    moderationUi.labelers = Array.isArray(labelers) ? labelers : [];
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

export async function subscribeLabeler(input: string): Promise<void> {
  ensureReady();
  moderationUi.labelers = await requestSubscribeLabeler(input);
}

export async function unsubscribeLabeler(did: string): Promise<void> {
  ensureReady();
  moderationUi.labelers = await requestUnsubscribeLabeler(did);
}
