export type DeckColumnKind = "following" | "discover" | "bookmarks" | "feed";

export interface DeckColumn {
  id: string;
  kind: DeckColumnKind;
  target?: string;
  title?: string;
}

const STORAGE_KEY = "urara-desktop.deck";

function defaultColumns(): DeckColumn[] {
  return [
    { id: "following", kind: "following" },
    { id: "discover", kind: "discover" },
    { id: "bookmarks", kind: "bookmarks" },
  ];
}

function isColumnKind(value: string): value is DeckColumnKind {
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
    if (typeof kind !== "string" || !isColumnKind(kind)) continue;
    if (kind === "feed" && (typeof target !== "string" || !target.trim())) {
      continue;
    }
    seen.add(id);
    columns.push({
      id,
      kind,
      ...(typeof target === "string" ? { target } : {}),
      ...(typeof title === "string" ? { title } : {}),
    });
  }
  return columns.length > 0 ? columns : null;
}

export const deck = $state<{ columns: DeckColumn[] }>({
  columns: defaultColumns(),
});

function persist() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(deck.columns));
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
  const base = kind === "feed" ? "feed" : kind;
  idCounter += 1;
  return `${base}-${Date.now().toString(36)}-${idCounter}`;
}

export function hasColumnKind(
  kind: Exclude<DeckColumnKind, "feed">,
): boolean {
  return deck.columns.some((column) => column.kind === kind);
}

export function hasFeedColumn(uri: string): boolean {
  return deck.columns.some(
    (column) => column.kind === "feed" && column.target === uri,
  );
}

export function addColumn(
  kind: Exclude<DeckColumnKind, "feed">,
): string | null;
export function addColumn(
  kind: "feed",
  target: string,
  title?: string,
): string | null;
export function addColumn(
  kind: DeckColumnKind,
  target?: string,
  title?: string,
): string | null {
  if (kind === "feed") {
    const uri = target?.trim();
    if (!uri || hasFeedColumn(uri)) return null;
    const id = nextId(kind);
    deck.columns = [
      ...deck.columns,
      { id, kind, target: uri, title: title?.trim() || undefined },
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

export function removeColumn(id: string) {
  deck.columns = deck.columns.filter((column) => column.id !== id);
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
