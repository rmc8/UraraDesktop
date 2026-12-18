import { parseStoredDraft, type StoredDraft } from "$lib/domain/composeModel";

const DRAFTS_PREFIX = "urara-desktop.drafts";
const LEGACY_DRAFT_PREFIX = "urara-desktop.draft";
const ACTIVE_PREFIX = "urara-desktop.draftActive";

export interface DraftEntry extends StoredDraft {
  id: string;
  updatedAt: number;
}

export const draftsState = $state<{
  did: string | null;
  items: DraftEntry[];
  activeId: string | null;
}>({
  did: null,
  items: [],
  activeId: null,
});

function draftsKey(did: string): string {
  return `${DRAFTS_PREFIX}.${did}`;
}

function legacyKey(did: string): string {
  return `${LEGACY_DRAFT_PREFIX}.${did}`;
}

function activeKey(did: string): string {
  return `${ACTIVE_PREFIX}.${did}`;
}

export function newDraftId(): string {
  return `draft-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
}

function parseEntry(value: unknown): DraftEntry | null {
  if (!value || typeof value !== "object") return null;
  const raw = value as Record<string, unknown>;
  if (typeof raw.id !== "string" || !raw.id) return null;
  const stored = parseStoredDraft(JSON.stringify(raw));
  return {
    ...stored,
    id: raw.id,
    updatedAt: typeof raw.updatedAt === "number" ? raw.updatedAt : Date.now(),
  };
}

function persistDrafts(did: string, items: readonly DraftEntry[]): void {
  try {
    localStorage.setItem(draftsKey(did), JSON.stringify(items));
  } catch {
    // storage may be full or unavailable; keep the in-memory drafts
  }
}

function persistActive(did: string, activeId: string | null): void {
  try {
    if (activeId) localStorage.setItem(activeKey(did), activeId);
    else localStorage.removeItem(activeKey(did));
  } catch {
    // storage may be unavailable in private contexts
  }
}

/** Load drafts for an account, migrating the legacy single-draft key once. */
export function loadDrafts(did: string): void {
  if (draftsState.did === did) return;
  draftsState.did = did;
  let items: DraftEntry[] = [];
  try {
    const raw = localStorage.getItem(draftsKey(did));
    if (raw) {
      const parsed: unknown = JSON.parse(raw);
      if (Array.isArray(parsed)) {
        items = parsed
          .map(parseEntry)
          .filter((entry): entry is DraftEntry => entry !== null);
      }
    }
  } catch {
    items = [];
  }

  if (items.length === 0) {
    try {
      const legacy = localStorage.getItem(legacyKey(did));
      if (legacy !== null) {
        const stored = parseStoredDraft(legacy);
        const hasContent =
          stored.text.trim().length > 0 ||
          (stored.images?.length ?? 0) > 0 ||
          Boolean(
            stored.threadRoot ||
              stored.threadParent ||
              stored.threadActive ||
              stored.poll,
          );
        if (hasContent) {
          items = [
            { ...stored, id: newDraftId(), updatedAt: Date.now() },
          ];
        }
        localStorage.setItem(draftsKey(did), JSON.stringify(items));
        localStorage.removeItem(legacyKey(did));
      }
    } catch {
      // ignore malformed or unavailable legacy storage
    }
  }

  let activeId: string | null = null;
  try {
    const saved = localStorage.getItem(activeKey(did));
    if (saved && items.some((item) => item.id === saved)) activeId = saved;
  } catch {
    activeId = null;
  }
  if (!activeId) {
    const newest = [...items].sort((a, b) => b.updatedAt - a.updatedAt)[0];
    activeId = newest?.id ?? null;
  }
  draftsState.items = items;
  draftsState.activeId = activeId;
  persistActive(did, activeId);
}

/** Insert or update a draft and mark it active. */
export function upsertDraft(
  did: string,
  id: string,
  data: StoredDraft,
  updatedAt: number = Date.now(),
): void {
  if (draftsState.did !== did) return;
  const entry: DraftEntry = { ...data, id, updatedAt };
  const index = draftsState.items.findIndex((item) => item.id === id);
  const items = [...draftsState.items];
  if (index === -1) items.push(entry);
  else items[index] = entry;
  draftsState.items = items;
  draftsState.activeId = id;
  persistDrafts(did, items);
  persistActive(did, id);
}

/** Remove a draft entry; clearing the active draft leaves no active id. */
export function removeDraft(did: string, id: string): void {
  if (draftsState.did !== did) return;
  if (!draftsState.items.some((item) => item.id === id)) return;
  const items = draftsState.items.filter((item) => item.id !== id);
  draftsState.items = items;
  if (draftsState.activeId === id) {
    draftsState.activeId = null;
    persistActive(did, null);
  }
  persistDrafts(did, items);
}

export function setActiveDraft(did: string, id: string | null): void {
  if (draftsState.did !== did) return;
  draftsState.activeId = id;
  persistActive(did, id);
}

export function clearDraftsState(): void {
  draftsState.did = null;
  draftsState.items = [];
  draftsState.activeId = null;
}
