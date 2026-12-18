import {
  defaultColumns,
  isDeckTargetFeedKind,
  parseStoredDeck,
  serializeDeckColumns,
  type DeckBuiltInKind,
  type DeckColumn,
  type DeckColumnKind,
  type DeckColumnSettings,
  type DeckTargetFeedKind,
} from "$lib/domain/deckModel";
import {
  createColumnState,
  removeColumnState,
} from "$lib/state/columnRegistry";
import { deckUi, focusColumn } from "$lib/state/deckUi.svelte";

export function updateColumnSettings(
  columnId: string,
  patch: Partial<DeckColumnSettings>,
): void {
  deck.columns = deck.columns.map((column) =>
    column.id === columnId
      ? { ...column, settings: { ...column.settings, ...patch } }
      : column,
  );
  persist();
}

/** Persist a display title on a column, e.g. the query of a search column. */
export function setColumnTitle(columnId: string, title: string): void {
  const trimmed = title.trim();
  const target = deck.columns.find((column) => column.id === columnId);
  if (!target || (target.title ?? "") === trimmed) return;
  deck.columns = deck.columns.map((column) =>
    column.id === columnId
      ? { ...column, title: trimmed || undefined }
      : column,
  );
  persist();
}

const STORAGE_KEY = "urara-desktop.deck";
let activeAccountDid: string | null = null;

export const deck = $state<{ columns: DeckColumn[] }>({
  columns: defaultColumns(),
});

function persist() {
  try {
    localStorage.setItem(
      storageKeyFor(activeAccountDid),
      serializeDeckColumns(deck.columns),
    );
  } catch {
    // storage may be unavailable in private contexts
  }
}

function storageKeyFor(did: string | null): string {
  return did ? `${STORAGE_KEY}.${did}` : STORAGE_KEY;
}

function loadDeckFor(did: string | null): void {
  deckUi.focusColumnId = null;
  deckUi.activeColumnId = null;
  for (const column of deck.columns) {
    if (column.kind === "profile") removeColumnState("profile", column.id);
    if (column.kind === "thread") removeColumnState("thread", column.id);
    if (column.kind === "search") removeColumnState("search", column.id);
  }
  const key = storageKeyFor(did);
  try {
    let saved = localStorage.getItem(key);
    if (saved === null && did !== null) {
      // One-time migration of the old account-agnostic deck layout.
      saved = localStorage.getItem(STORAGE_KEY);
      if (saved !== null) {
        localStorage.setItem(key, saved);
        localStorage.removeItem(STORAGE_KEY);
      }
    }
    if (saved !== null) {
      const parsed = parseStoredDeck(saved);
      if (parsed) {
        deck.columns = parsed;
        ensureSearchStates(parsed);
        return;
      }
    }
  } catch {
    // ignore malformed or unavailable storage
  }
  deck.columns = defaultColumns();
  ensureSearchStates(deck.columns);
}

export function initDeck() {
  activeAccountDid = null;
  loadDeckFor(null);
}

/** Load the deck columns saved for the active account (or the guest deck). */
export function switchDeckAccount(did: string | null): void {
  const next = did?.trim() || null;
  if (next === activeAccountDid) return;
  activeAccountDid = next;
  loadDeckFor(next);
}

function ensureSearchStates(columns: readonly DeckColumn[]): void {
  for (const column of columns) {
    if (column.kind === "search") createColumnState("search", column.id);
  }
}

let idCounter = 0;

function nextId(kind: DeckColumnKind): string {
  idCounter += 1;
  return `${kind}-${Date.now().toString(36)}-${idCounter}`;
}

export function hasColumnKind(kind: DeckBuiltInKind): boolean {
  return deck.columns.some((column) => column.kind === kind);
}

/** Focus an existing target feed column, or add it and focus it. */
export function ensureTargetColumn(
  kind: DeckTargetFeedKind,
  target: string,
  title?: string,
): string | null {
  const value = target.trim();
  if (!value) return null;
  const existing = deck.columns.find(
    (column) => column.kind === kind && column.target === value,
  );
  if (existing) {
    focusColumn(existing.id);
    return existing.id;
  }
  const id = addColumn(kind, value, title);
  if (id) focusColumn(id);
  return id;
}

/** Focus an existing built-in column, or add it at the end of the deck. */
export function ensureColumn(kind: DeckBuiltInKind): string | null {
  const existing = deck.columns.find((column) => column.kind === kind);
  if (existing) {
    focusColumn(existing.id);
    return existing.id;
  }
  const id = addColumn(kind);
  if (id) focusColumn(id);
  return id;
}

export function hasFeedColumn(uri: string): boolean {
  return hasTargetColumn("feed", uri);
}

export function hasTargetColumn(kind: DeckTargetFeedKind, target: string): boolean {
  return deck.columns.some(
    (column) => column.kind === kind && column.target === target,
  );
}

export function addColumn(kind: DeckBuiltInKind): string | null;
export function addColumn(
  kind: DeckTargetFeedKind,
  target: string,
  title?: string,
): string | null;
export function addColumn(
  kind: DeckBuiltInKind | DeckTargetFeedKind,
  target?: string,
  title?: string,
): string | null {
  if (isDeckTargetFeedKind(kind)) {
    const value = target?.trim();
    if (!value || hasTargetColumn(kind, value)) return null;
    const id = nextId(kind);
    const trimmedTitle = title?.trim();
    deck.columns = [
      ...deck.columns,
      {
        id,
        kind,
        target: value,
        ...(trimmedTitle ? { title: trimmedTitle } : {}),
      },
    ];
    persist();
    return id;
  }
  if (hasColumnKind(kind)) return null;
  const id = nextId(kind);
  if (kind === "search") createColumnState("search", id);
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
    focusColumn(existing.id);
    return existing.id;
  }
  const id = nextId("profile");
  createColumnState("profile", id);
  deck.columns = [...deck.columns, { id, kind: "profile", target }];
  focusColumn(id);
  return id;
}

export function openThreadColumn(uri: string): string | null {
  const target = uri.trim();
  if (!target) return null;
  const existing = deck.columns.find(
    (column) => column.kind === "thread" && column.target === target,
  );
  if (existing) {
    focusColumn(existing.id);
    return existing.id;
  }
  const id = nextId("thread");
  createColumnState("thread", id);
  deck.columns = [...deck.columns, { id, kind: "thread", target }];
  focusColumn(id);
  return id;
}

export function removeEphemeralColumns(): void {
  const ephemeralIds = deck.columns
    .filter((column) => column.kind === "profile" || column.kind === "thread")
    .map((column) => column.id);
  if (ephemeralIds.length === 0) return;
  deck.columns = deck.columns.filter(
    (column) => column.kind !== "profile" && column.kind !== "thread",
  );
  for (const id of ephemeralIds) {
    removeColumnState("profile", id);
    removeColumnState("thread", id);
  }
  if (deckUi.focusColumnId && ephemeralIds.includes(deckUi.focusColumnId)) {
    deckUi.focusColumnId = null;
  }
  if (deckUi.activeColumnId && ephemeralIds.includes(deckUi.activeColumnId)) {
    deckUi.activeColumnId = null;
  }
}

export function removeColumn(id: string) {
  const removed = deck.columns.find((column) => column.id === id);
  if (!removed) return;
  deck.columns = deck.columns.filter((column) => column.id !== id);
  if (removed.kind === "profile") removeColumnState("profile", id);
  if (removed.kind === "thread") removeColumnState("thread", id);
  if (removed.kind === "search") removeColumnState("search", id);
  if (deckUi.focusColumnId === id) deckUi.focusColumnId = null;
  if (deckUi.activeColumnId === id) deckUi.activeColumnId = null;
  persist();
}

export function moveColumnTo(id: string, toIndex: number): void {
  if (!Number.isFinite(toIndex)) return;
  const fromIndex = deck.columns.findIndex((column) => column.id === id);
  if (fromIndex < 0) return;
  const target = Math.max(
    0,
    Math.min(deck.columns.length - 1, Math.trunc(toIndex)),
  );
  if (target === fromIndex) return;
  const columns = [...deck.columns];
  const [column] = columns.splice(fromIndex, 1);
  if (!column) return;
  columns.splice(target, 0, column);
  deck.columns = columns;
  persist();
}

export function moveColumn(id: string, direction: -1 | 1) {
  const index = deck.columns.findIndex((column) => column.id === id);
  if (index < 0) return;
  moveColumnTo(id, index + direction);
}
