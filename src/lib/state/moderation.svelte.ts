import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";

export interface ModerationActor {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  description?: string | null;
}

export interface BlockedActor extends ModerationActor {
  blockUri: string;
}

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
    const [mutes, blocks] = await Promise.all([
      invoke<ModerationActor[]>("list_mutes"),
      invoke<BlockedActor[]>("list_blocks"),
    ]);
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
  await invoke("mute_actor", { actor });
}

export async function unmuteActor(actor: string): Promise<void> {
  ensureReady();
  await invoke("unmute_actor", { actor });
}

export async function blockActor(did: string): Promise<string> {
  ensureReady();
  return invoke<string>("block_actor", { did });
}

export async function unblockActor(blockUri: string): Promise<void> {
  ensureReady();
  await invoke("unblock_actor", { blockUri });
}
