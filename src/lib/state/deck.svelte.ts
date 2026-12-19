import {
  defaultColumns,
  isDeckTargetFeedKind,
  parseStoredWorkspaces,
  serializeWorkspaces,
  type DeckBuiltInKind,
  type DeckColumn,
  type DeckColumnKind,
  type DeckColumnSettings,
  type DeckDisplayMode,
  type DeckTargetFeedKind,
  type DeckWorkspace,
} from "$lib/domain/deckModel";
import {
  createColumnState,
  removeColumnState,
} from "$lib/state/columnRegistry";
import { closeDeckWindow } from "$lib/state/deckWindow.svelte";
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
const DISPLAY_MODE_KEY = "urara-desktop.deck-display";
let activeAccountDid: string | null = null;

function defaultWorkspace(): DeckWorkspace {
  return { id: "default", name: "", columns: defaultColumns() };
}

export const deck = $state<{
  columns: DeckColumn[];
  workspaces: DeckWorkspace[];
  activeWorkspaceId: string;
}>({
  columns: defaultColumns(),
  workspaces: [defaultWorkspace()],
  activeWorkspaceId: "default",
});

export const deckDisplay = $state<{ mode: DeckDisplayMode }>({ mode: "columns" });


function persist() {
  const snapshot = deck.workspaces.map((workspace) =>
    workspace.id === deck.activeWorkspaceId
      ? { ...workspace, columns: deck.columns }
      : workspace,
  );
  if (!snapshot.some((workspace) => workspace.id === deck.activeWorkspaceId)) {
    snapshot.push({
      id: deck.activeWorkspaceId,
      name: "",
      columns: deck.columns,
    });
  }
  deck.workspaces = snapshot;
  try {
    localStorage.setItem(
      storageKeyFor(activeAccountDid),
      serializeWorkspaces(snapshot, deck.activeWorkspaceId),
    );
  } catch {
    // storage may be unavailable in private contexts
  }
}

function storageKeyFor(did: string | null): string {
  return did ? `${STORAGE_KEY}.${did}` : STORAGE_KEY;
}

function removeColumnStates(columns: readonly DeckColumn[]): void {
  for (const column of columns) {
    if (column.kind === "profile") removeColumnState("profile", column.id);
    if (column.kind === "thread") removeColumnState("thread", column.id);
    if (column.kind === "search") removeColumnState("search", column.id);
  }
}

function loadDeckFor(did: string | null): void {
  deckUi.focusColumnId = null;
  deckUi.activeColumnId = null;
  removeColumnStates(deck.columns);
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
      const parsed = parseStoredWorkspaces(saved);
      if (parsed) {
        deck.workspaces = parsed.workspaces;
        deck.activeWorkspaceId = parsed.activeId;
        deck.columns =
          parsed.workspaces.find((workspace) => workspace.id === parsed.activeId)
            ?.columns ?? parsed.workspaces[0]!.columns;
        ensureSearchStates(deck.columns);
        return;
      }
    }
  } catch {
    // ignore malformed or unavailable storage
  }
  deck.workspaces = [defaultWorkspace()];
  deck.activeWorkspaceId = "default";
  deck.columns = defaultColumns();
  ensureSearchStates(deck.columns);
}

export function initDeck() {
  activeAccountDid = null;
  loadDeckFor(null);
  try {
    deckDisplay.mode =
      localStorage.getItem(DISPLAY_MODE_KEY) === "tiles" ? "tiles" : "columns";
  } catch {
    deckDisplay.mode = "columns";
  }
}

/** Load the deck columns saved for the active account (or the guest deck). */
export function switchDeckAccount(did: string | null): void {
  const next = did?.trim() || null;
  if (next === activeAccountDid) return;
  activeAccountDid = next;
  loadDeckFor(next);
}

export function setDeckDisplayMode(mode: DeckDisplayMode): void {
  deckDisplay.mode = mode;
  try {
    localStorage.setItem(DISPLAY_MODE_KEY, mode);
  } catch {
    // storage may be unavailable in private contexts
  }
}

function ensureSearchStates(columns: readonly DeckColumn[]): void {
  for (const column of columns) {
    if (column.kind === "search") createColumnState("search", column.id);
  }
}

let idCounter = 0;
let workspaceCounter = 0;

function nextId(kind: DeckColumnKind): string {
  idCounter += 1;
  return `${kind}-${Date.now().toString(36)}-${idCounter}`;
}

function nextWorkspaceId(): string {
  workspaceCounter += 1;
  return `deck-${Date.now().toString(36)}-${workspaceCounter}`;
}

function activateWorkspace(id: string): boolean {
  const target = deck.workspaces.find((workspace) => workspace.id === id);
  if (!target) return false;
  deckUi.focusColumnId = null;
  deckUi.activeColumnId = null;
  removeColumnStates(deck.columns);
  deck.activeWorkspaceId = target.id;
  deck.columns = target.columns;
  ensureSearchStates(deck.columns);
  return true;
}

export function switchWorkspace(id: string): boolean {
  if (id === deck.activeWorkspaceId) return false;
  persist();
  const ok = activateWorkspace(id);
  if (ok) persist();
  return ok;
}

export function createWorkspace(name: string): string {
  persist();
  const id = nextWorkspaceId();
  const trimmed = name.trim().slice(0, 60);
  const fallback = `Deck ${deck.workspaces.length + 1}`;
  deck.workspaces = [
    ...deck.workspaces,
    { id, name: trimmed || fallback, columns: defaultColumns() },
  ];
  activateWorkspace(id);
  persist();
  return id;
}

export function renameWorkspace(id: string, name: string): void {
  const trimmed = name.trim().slice(0, 60);
  const target = deck.workspaces.find((workspace) => workspace.id === id);
  if (!target || target.name === trimmed) return;
  deck.workspaces = deck.workspaces.map((workspace) =>
    workspace.id === id ? { ...workspace, name: trimmed } : workspace,
  );
  persist();
}

export function deleteWorkspace(id: string): boolean {
  if (deck.workspaces.length <= 1) return false;
  if (!deck.workspaces.some((workspace) => workspace.id === id)) return false;
  if (id === deck.activeWorkspaceId) {
    const next = deck.workspaces.find((workspace) => workspace.id !== id);
    if (!next) return false;
    deck.workspaces = deck.workspaces.filter((workspace) => workspace.id !== id);
    activateWorkspace(next.id);
  } else {
    deck.workspaces = deck.workspaces.filter((workspace) => workspace.id !== id);
  }
  persist();
  return true;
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
    closeDeckWindow();
    focusColumn(existing.id);
    return existing.id;
  }
  const id = nextId("profile");
  createColumnState("profile", id);
  deck.columns = [...deck.columns, { id, kind: "profile", target }];
  closeDeckWindow();
  focusColumn(id);
  return id;
}

/**
 * Open a hashtag topic column. Topic columns persist with the workspace so
 * returning to a hashtag reuses the existing column.
 */
export function openTopicColumn(topic: string): string | null {
  const target = topic.trim();
  if (!target) return null;
  const existing = deck.columns.find(
    (column) => column.kind === "topic" && column.target === target,
  );
  if (existing) {
    focusColumn(existing.id);
    return existing.id;
  }
  const id = nextId("topic");
  deck.columns = [...deck.columns, { id, kind: "topic", target }];
  persist();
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
    closeDeckWindow();
    focusColumn(existing.id);
    return existing.id;
  }
  const id = nextId("thread");
  createColumnState("thread", id);
  deck.columns = [...deck.columns, { id, kind: "thread", target }];
  closeDeckWindow();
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
