import { setThreadMuted } from "$lib/api/thread";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";

const STORAGE_PREFIX = "urara-desktop.muted-threads";

export const threadMuteState = $state<{
  roots: string[];
  pending: string | null;
  error: AppError | null;
}>({
  roots: [],
  pending: null,
  error: null,
});

let cacheDid: string | null = null;

function storageKey(did: string | null): string {
  return `${STORAGE_PREFIX}.${did ?? "guest"}`;
}

function readRoots(did: string | null): string[] {
  try {
    const raw = localStorage.getItem(storageKey(did));
    if (!raw) return [];
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (item): item is string => typeof item === "string" && item.length > 0,
    );
  } catch {
    return [];
  }
}

function persist(): void {
  try {
    localStorage.setItem(storageKey(cacheDid), JSON.stringify(threadMuteState.roots));
  } catch {
    // storage may be unavailable in private contexts
  }
}

/** Load muted thread roots for the active account. */
export function switchThreadMuteAccount(did: string | null): void {
  cacheDid = did?.trim() || null;
  threadMuteState.roots = readRoots(cacheDid);
  threadMuteState.pending = null;
  threadMuteState.error = null;
}

export function isThreadMuted(root: string | null | undefined): boolean {
  return Boolean(root && threadMuteState.roots.includes(root));
}

/** Mute or unmute a thread root, updating the local list on success. */
export async function toggleThreadMute(root: string): Promise<boolean> {
  const normalized = root.trim();
  if (
    !normalized ||
    !isTauriRuntime() ||
    auth.status !== "ready" ||
    threadMuteState.pending
  ) {
    return false;
  }
  const wasMuted = threadMuteState.roots.includes(normalized);
  const selection = auth.selection;
  threadMuteState.pending = normalized;
  threadMuteState.error = null;
  try {
    await setThreadMuted(normalized, !wasMuted);
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    threadMuteState.roots = wasMuted
      ? threadMuteState.roots.filter((item) => item !== normalized)
      : [normalized, ...threadMuteState.roots];
    persist();
    return true;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      threadMuteState.error = toAppError(error, "moderation");
    }
    return false;
  } finally {
    if (threadMuteState.pending === normalized) threadMuteState.pending = null;
  }
}
