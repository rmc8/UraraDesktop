import {
  createProfileColumnState,
  removeProfileColumnState,
} from "$lib/profile.svelte";

export type DeckBuiltInKind = "following" | "discover" | "bookmarks";
export type DeckFeedKind = DeckBuiltInKind | "feed";
export type DeckColumnKind = DeckFeedKind | "profile";

interface DeckColumnBase {
  id: string;
  title?: string;
}

export type DeckColumn =
  | (DeckColumnBase & { kind: DeckBuiltInKind })
  | (DeckColumnBase & { kind: "feed"; target: string })
  | (DeckColumnBase & { kind: "profile"; target: string });

export type DeckFeedColumn = Exclude<DeckColumn, { kind: "profile" }>;
export type DeckProfileColumn = Extract<DeckColumn, { kind: "profile" }>;

/** One-shot request for DeckView to reveal a column after it is added. */
export const deckUi = $state<{ focusColumnId: string | null }>({
  focusColumnId: null,
});

const STORAGE_KEY = "urara-desktop.deck";

function defaultColumns(): DeckColumn[] {
  return [
    { id: "following", kind: "following" },
    { id: "discover", kind: "discover" },
    { id: "bookmarks", kind: "bookmarks" },
  ];
}

function isPersistedKind(value: string): value is DeckFeedKind {
  return (
    value === "following" ||
    value === "discover" ||
    value === "bookmarks" ||
    value === "feed"
  );
}

function sanitizeColumns(value: unknown): DeckColumn[] | null {
  if (!Array.isArray(value)) return null;
  const seen = new Set<string>();
  const columns: DeckColumn[] = [];
  for (const item of value) {
    if (!item || typeof item !== "object") continue;
    const { id, kind, target, title } = item as Record<string, unknown>;
    if (typeof id !== "string" || !id || seen.has(id)) continue;
    if (typeof kind !== "string" || !isPersistedKind(kind)) continue;
    const columnTitle = typeof title === "string" ? { title } : {};
    if (kind === "feed") {
      if (typeof target !== "string" || !target.trim()) continue;
      seen.add(id);
      columns.push({ id, kind, target, ...columnTitle });
    } else {
      seen.add(id);
      columns.push({ id, kind, ...columnTitle });
    }
  }
  return columns.length > 0 ? columns : null;
}

export const deck = $state<{ columns: DeckColumn[] }>({
  columns: defaultColumns(),
});

function persist() {
  try {
    const persisted = deck.columns.filter(
      (column) => column.kind !== "profile",
    );
    localStorage.setItem(STORAGE_KEY, JSON.stringify(persisted));
  } catch {
    // storage may be unavailable in private contexts
  }
}

export function initDeck() {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved) {
      const parsed = sanitizeColumns(JSON.parse(saved));
      if (parsed) {
        deck.columns = parsed;
        return;
      }
    }
  } catch {
    // ignore malformed or unavailable storage
  }
  deck.columns = defaultColumns();
}

let idCounter = 0;

function nextId(kind: DeckColumnKind): string {
  idCounter += 1;
  return `${kind}-${Date.now().toString(36)}-${idCounter}`;
}

export function hasColumnKind(kind: DeckBuiltInKind): boolean {
  return deck.columns.some((column) => column.kind === kind);
}

export function hasFeedColumn(uri: string): boolean {
  return deck.columns.some(
    (column) => column.kind === "feed" && column.target === uri,
  );
}

export function addColumn(kind: DeckBuiltInKind): string | null;
export function addColumn(
  kind: "feed",
  target: string,
  title?: string,
): string | null;
export function addColumn(
  kind: DeckFeedKind,
  target?: string,
  title?: string,
): string | null {
  if (kind === "feed") {
    const uri = target?.trim();
    if (!uri || hasFeedColumn(uri)) return null;
    const id = nextId(kind);
    const trimmedTitle = title?.trim();
    deck.columns = [
      ...deck.columns,
      {
        id,
        kind,
        target: uri,
        ...(trimmedTitle ? { title: trimmedTitle } : {}),
      },
    ];
    persist();
    return id;
  }
  if (hasColumnKind(kind)) return null;
  const id = nextId(kind);
  deck.columns = [...deck.columns, { id, kind }];
  persist();
  return id;
}

/**
 * Open an ephemeral profile column. Profile columns are not persisted and
 * disappear when the app restarts.
 */
export function openProfileColumn(actor: string): string | null {
  const target = actor.trim();
  if (!target) return null;
  const existing = deck.columns.find(
    (column) => column.kind === "profile" && column.target === target,
  );
  if (existing) {
    deckUi.focusColumnId = existing.id;
    return existing.id;
  }
  const id = nextId("profile");
  createProfileColumnState(id);
  deck.columns = [...deck.columns, { id, kind: "profile", target }];
  deckUi.focusColumnId = id;
  return id;
}

export function removeProfileColumns(): void {
  const profileIds = deck.columns
    .filter((column) => column.kind === "profile")
    .map((column) => column.id);
  if (profileIds.length === 0) return;
  deck.columns = deck.columns.filter((column) => column.kind !== "profile");
  for (const id of profileIds) removeProfileColumnState(id);
}

export function removeColumn(id: string) {
  const removed = deck.columns.find((column) => column.id === id);
  if (!removed) return;
  deck.columns = deck.columns.filter((column) => column.id !== id);
  if (removed.kind === "profile") removeProfileColumnState(id);
  persist();
}

export function moveColumn(id: string, direction: -1 | 1) {
  const index = deck.columns.findIndex((column) => column.id === id);
  const next = index + direction;
  if (index < 0 || next < 0 || next >= deck.columns.length) return;
  const columns = [...deck.columns];
  [columns[index], columns[next]] = [columns[next], columns[index]];
  deck.columns = columns;
  persist();
}
