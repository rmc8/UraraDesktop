import type { ComposeImage, StoredDraft } from "$lib/domain/composeModel";
import { toAppError } from "$lib/domain/errors";
import {
  isScheduledDue,
  parseScheduledPosts,
  scheduledDraftHasContent,
  type ScheduledPost,
} from "$lib/domain/scheduleModel";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { publishPost } from "$lib/state/compose.svelte";

const STORAGE_PREFIX = "urara-desktop.scheduled";

export const scheduledState = $state<{
  did: string | null;
  items: ScheduledPost[];
}>({
  did: null,
  items: [],
});

let running = false;

function storageKey(did: string): string {
  return `${STORAGE_PREFIX}.${did}`;
}

function persist(): void {
  const did = scheduledState.did;
  if (!did) return;
  try {
    localStorage.setItem(storageKey(did), JSON.stringify(scheduledState.items));
  } catch {
    // storage may be unavailable; keep the in-memory queue
  }
}

export function newScheduledId(): string {
  return `sched-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
}

export function switchScheduledAccount(did: string | null): void {
  const next = did?.trim() || null;
  if (scheduledState.did === next) return;
  scheduledState.did = next;
  if (!next) {
    scheduledState.items = [];
    return;
  }
  try {
    scheduledState.items = parseScheduledPosts(
      localStorage.getItem(storageKey(next)),
    );
  } catch {
    scheduledState.items = [];
  }
  void runDueScheduledPosts();
}

export function addScheduledPost(
  draft: StoredDraft,
  dueAt: number,
): ScheduledPost | null {
  const did = scheduledState.did;
  if (!did || !Number.isFinite(dueAt)) return null;
  if (!scheduledDraftHasContent(draft)) return null;
  const item: ScheduledPost = {
    id: newScheduledId(),
    dueAt,
    draft,
    error: null,
  };
  scheduledState.items = [...scheduledState.items, item].sort(
    (a, b) => a.dueAt - b.dueAt,
  );
  persist();
  return item;
}

export function removeScheduledPost(id: string): void {
  scheduledState.items = scheduledState.items.filter((item) => item.id !== id);
  persist();
}

export function retryScheduledPost(id: string): void {
  scheduledState.items = scheduledState.items.map((item) =>
    item.id === id ? { ...item, error: null } : item,
  );
  persist();
  void runDueScheduledPosts();
}

function draftImages(draft: StoredDraft): ComposeImage[] {
  return (draft.images ?? []).map((image) => {
    const comma = image.dataUrl.indexOf(",");
    return {
      data: comma >= 0 ? image.dataUrl.slice(comma + 1) : image.dataUrl,
      mimeType: image.mimeType,
      alt: image.alt,
      width: image.width,
      height: image.height,
    };
  });
}

async function publishScheduled(item: ScheduledPost): Promise<void> {
  const draft = item.draft;
  const settings = {
    langs: draft.langs,
    replyRestriction: draft.replyRestriction,
    allowQuotes: draft.allowQuotes,
    selfLabels: draft.selfLabels,
  };
  const first = await publishPost(draft.text, "new", null, {
    images: draftImages(draft),
    poll: draft.poll
      ? {
          options: draft.poll.options
            .map((option) => option.trim())
            .filter(Boolean),
          duration: draft.poll.duration,
        }
      : undefined,
    ...settings,
  });
  let parent = first;
  for (const text of draft.threadPosts ?? []) {
    const trimmed = text.trim();
    if (!trimmed) continue;
    parent = await publishPost(trimmed, "new", null, {
      replyRoot: first,
      replyParent: parent,
      ...settings,
    });
  }
}

/** Publish every due scheduled post for the active account. */
export async function runDueScheduledPosts(): Promise<void> {
  if (
    running ||
    !isTauriRuntime() ||
    auth.status !== "ready" ||
    !scheduledState.did
  ) {
    return;
  }
  const did = scheduledState.did;
  const selection = auth.selection;
  const due = scheduledState.items.filter((item) =>
    isScheduledDue(item, Date.now()),
  );
  if (due.length === 0) return;
  running = true;
  try {
    for (const item of due) {
      if (
        scheduledState.did !== did ||
        auth.status !== "ready" ||
        auth.selection !== selection
      ) {
        break;
      }
      try {
        await publishScheduled(item);
        if (scheduledState.did === did) removeScheduledPost(item.id);
      } catch (error) {
        if (scheduledState.did !== did) break;
        const detail = toAppError(error, "compose").detail ?? "failed";
        scheduledState.items = scheduledState.items.map((entry) =>
          entry.id === item.id ? { ...entry, error: detail } : entry,
        );
        persist();
      }
    }
  } finally {
    running = false;
  }
}

/** Start the periodic runner; returns a teardown function. */
export function startScheduledPostRunner(): () => void {
  if (typeof window === "undefined") return () => {};
  const timer = window.setInterval(() => {
    void runDueScheduledPosts();
  }, 30_000);
  void runDueScheduledPosts();
  return () => window.clearInterval(timer);
}


