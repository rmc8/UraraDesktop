import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import type { StandardSiteInfo } from "$lib/domain/post";

interface StandardSiteOverlay {
  reacted?: boolean;
  reactionUri?: string | null;
  count?: number;
  pending?: boolean;
  error?: AppError | null;
}

export interface StandardSiteActionState {
  reacted: boolean;
  count: number;
  pending: boolean;
  error: AppError | null;
}

let overlays = $state<Record<string, StandardSiteOverlay>>({});

function update(
  subjectUri: string,
  patch: Partial<StandardSiteOverlay>,
): void {
  overlays[subjectUri] = { ...overlays[subjectUri], ...patch };
}

function snapshot(info: StandardSiteInfo) {
  const overlay = overlays[info.subjectUri];
  return {
    reacted: overlay?.reacted ?? Boolean(info.reactionUri),
    reactionUri:
      overlay?.reactionUri !== undefined
        ? overlay.reactionUri
        : (info.reactionUri ?? null),
    count: overlay?.count ?? info.count,
  };
}

export function standardSiteActionFor(
  info: StandardSiteInfo,
): StandardSiteActionState {
  const overlay = overlays[info.subjectUri];
  const current = snapshot(info);
  return {
    reacted: current.reacted,
    count: current.count,
    pending: overlay?.pending ?? false,
    error: overlay?.error ?? null,
  };
}

export async function toggleStandardSite(info: StandardSiteInfo): Promise<void> {
  if (!info.subjectUri) return;
  if (overlays[info.subjectUri]?.pending) return;

  const current = snapshot(info);
  const next = !current.reacted;
  const nextCount = next
    ? current.count + 1
    : Math.max(0, current.count - 1);

  if (!isTauriRuntime() || auth.status !== "ready") {
    update(info.subjectUri, {
      reacted: next,
      reactionUri: next ? "local" : null,
      count: nextCount,
      pending: false,
      error: null,
    });
    return;
  }

  const selection = auth.selection;
  update(info.subjectUri, {
    reacted: next,
    count: nextCount,
    pending: true,
    error: null,
  });
  try {
    const uri = await invoke<string | null>("toggle_standard_site_reaction", {
      subjectUri: info.subjectUri,
      publication: info.kind === "publication",
      currentUri: current.reactionUri,
    });
    if (auth.status !== "ready" || auth.selection !== selection) return;
    update(info.subjectUri, {
      reacted: Boolean(uri),
      reactionUri: uri ?? null,
      pending: false,
      error: null,
    });
  } catch (error) {
    if (auth.status !== "ready" || auth.selection !== selection) return;
    update(info.subjectUri, {
      reacted: current.reacted,
      reactionUri: current.reactionUri,
      count: current.count,
      pending: false,
      error: toAppError(error, "standardSite"),
    });
  }
}

export function clearStandardSiteActions(): void {
  overlays = {};
}
