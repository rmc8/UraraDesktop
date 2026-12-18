import {
  createProfileColumnState,
  removeProfileColumnState,
} from "$lib/state/profile.svelte";
import {
  createThreadColumnState,
  removeThreadColumnState,
} from "$lib/state/thread.svelte";
import {
  ensureSearchColumnState,
  removeSearchColumnState,
} from "$lib/state/search.svelte";

export type DeckFeedBuiltInKind =
  | "following"
  | "discover"
  | "bookmarks"
  | "likes"
  | "media"
  | "replies"
  | "reposts";
export type DeckUtilityKind = "notifications" | "messages" | "search";
export type DeckBuiltInKind = DeckFeedBuiltInKind | DeckUtilityKind;
export type DeckTargetFeedKind =
  | "feed"
  | "author"
  | "list"
  | "author-likes"
  | "author-media"
  | "author-replies"
  | "author-reposts";
export type DeckFeedKind = DeckFeedBuiltInKind | DeckTargetFeedKind;

const TARGET_FEED_KINDS: readonly DeckTargetFeedKind[] = [
  "feed",
  "author",
  "list",
  "author-likes",
  "author-media",
  "author-replies",
  "author-reposts",
];

export function isDeckTargetFeedKind(
  value: string,
): value is DeckTargetFeedKind {
  return (TARGET_FEED_KINDS as readonly string[]).includes(value);
}
export type DeckColumnKind =
  | DeckFeedKind
  | DeckUtilityKind
  | "profile"
  | "thread";

export type DeckColumnWidth = "narrow" | "normal" | "wide";

export const DECK_COLUMN_WIDTHS: Record<DeckColumnWidth, number> = {
  narrow: 300,
  normal: 340,
  wide: 420,
};

export interface DeckColumnSettings {
  width?: DeckColumnWidth;
  hideReplies?: boolean;
  hideReposts?: boolean;
  autoRefresh?: boolean;
}

interface DeckColumnBase {
  id: string;
  title?: string;
  settings?: DeckColumnSettings;
}

export type DeckColumn =
  | (DeckColumnBase & { kind: DeckFeedBuiltInKind })
  | (DeckColumnBase & { kind: DeckTargetFeedKind; target: string })
  | (DeckColumnBase & { kind: DeckUtilityKind })
  | (DeckColumnBase & { kind: "profile"; target: string })
  | (DeckColumnBase & { kind: "thread"; target: string });

export type DeckFeedColumn = Extract<DeckColumn, { kind: DeckFeedKind }>;
export type DeckUtilityColumn = Extract<DeckColumn, { kind: DeckUtilityKind }>;
export type DeckProfileColumn = Extract<DeckColumn, { kind: "profile" }>;
export type DeckThreadColumn = Extract<DeckColumn, { kind: "thread" }>;

export function isDeckFeedColumn(column: DeckColumn): column is DeckFeedColumn {
  return (
    column.kind === "following" ||
    column.kind === "discover" ||
    column.kind === "bookmarks" ||
    column.kind === "likes" ||
    column.kind === "media" ||
    column.kind === "replies" ||
    column.kind === "reposts" ||
    isDeckTargetFeedKind(column.kind)
  );
}

/** One-shot request for DeckView to reveal a column after it is added. */
export const deckUi = $state<{
  focusColumnId: string | null;
  activeColumnId: string | null;
}>({
  focusColumnId: null,
  activeColumnId: null,
});

export function focusColumn(columnId: string): void {
  deckUi.focusColumnId = columnId;
  deckUi.activeColumnId = columnId;
}

export function setActiveColumn(columnId: string | null): void {
  deckUi.activeColumnId = columnId;
}

export const deckSettingsUi = $state<{ columnId: string | null }>({
  columnId: null,
});

export const deckManageUi = $state<{ open: boolean }>({ open: false });

export const deckAddUi = $state<{ open: boolean }>({ open: false });

export function openDeckManage(): void {
  deckManageUi.open = true;
}

export function closeDeckManage(): void {
  deckManageUi.open = false;
}

export function openDeckAddDialog(): void {
  deckAddUi.open = true;
}

export function closeDeckAddDialog(): void {
  deckAddUi.open = false;
}

export function openColumnSettings(columnId: string): void {
  deckSettingsUi.columnId = columnId;
}

export function closeColumnSettings(): void {
  deckSettingsUi.columnId = null;
}

export function columnWidth(column: DeckColumn): number {
  return DECK_COLUMN_WIDTHS[column.settings?.width ?? "normal"];
}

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

const STORAGE_KEY = "urara-desktop.deck";
let activeAccountDid: string | null = null;

function defaultColumns(): DeckColumn[] {
  return [
    { id: "following", kind: "following" },
    { id: "discover", kind: "discover" },
    { id: "bookmarks", kind: "bookmarks" },
  ];
}

function isPersistedKind(
  value: string,
): value is Exclude<DeckColumnKind, "profile" | "thread"> {
  return (
    value === "following" ||
    value === "discover" ||
    value === "bookmarks" ||
    value === "likes" ||
    value === "media" ||
    value === "replies" ||
    value === "reposts" ||
    value === "feed" ||
    value === "author" ||
    value === "list" ||
    isDeckTargetFeedKind(value) ||
    value === "notifications" ||
    value === "messages" ||
    value === "search"
  );
}

function sanitizeSettings(value: unknown): DeckColumnSettings | undefined {
  if (!value || typeof value !== "object") return undefined;
  const raw = value as Record<string, unknown>;
  const settings: DeckColumnSettings = {};
  if (raw.width === "narrow" || raw.width === "normal" || raw.width === "wide") {
    settings.width = raw.width;
  }
  for (const key of ["hideReplies", "hideReposts", "autoRefresh"] as const) {
    if (typeof raw[key] === "boolean") settings[key] = raw[key];
  }
  return Object.keys(settings).length > 0 ? settings : undefined;
}

function sanitizeColumns(value: unknown): DeckColumn[] | null {
  if (!Array.isArray(value)) return null;
  const seen = new Set<string>();
  const columns: DeckColumn[] = [];
  for (const item of value) {
    if (!item || typeof item !== "object") continue;
    const { id, kind, target, title, settings } = item as Record<
      string,
      unknown
    >;
    if (typeof id !== "string" || !id || seen.has(id)) continue;
    if (typeof kind !== "string" || !isPersistedKind(kind)) continue;
    const cleanSettings = sanitizeSettings(settings);
    const base = {
      id,
      ...(typeof title === "string" ? { title } : {}),
      ...(cleanSettings ? { settings: cleanSettings } : {}),
    };
    if (isDeckTargetFeedKind(kind)) {
      if (typeof target !== "string" || !target.trim()) continue;
      seen.add(id);
      columns.push({ ...base, kind, target });
    } else {
      seen.add(id);
      columns.push({ ...base, kind });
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
      (column) => column.kind !== "profile" && column.kind !== "thread",
    );
    localStorage.setItem(storageKeyFor(activeAccountDid), JSON.stringify(persisted));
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
    if (column.kind === "profile") removeProfileColumnState(column.id);
    if (column.kind === "thread") removeThreadColumnState(column.id);
    if (column.kind === "search") removeSearchColumnState(column.id);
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
      const parsed = sanitizeColumns(JSON.parse(saved));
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
    if (column.kind === "search") ensureSearchColumnState(column.id);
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
  if (kind === "search") ensureSearchColumnState(id);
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
  createProfileColumnState(id);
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
  createThreadColumnState(id);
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
    removeProfileColumnState(id);
    removeThreadColumnState(id);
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
  if (removed.kind === "profile") removeProfileColumnState(id);
  if (removed.kind === "thread") removeThreadColumnState(id);
  if (removed.kind === "search") removeSearchColumnState(id);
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
