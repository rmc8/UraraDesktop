import type { TimelineFeed } from "$lib/domain/timelineFeed";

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

export const DECK_COLUMN_ICON_OPTIONS = [
  "house",
  "globe",
  "bookmark",
  "heart",
  "image",
  "layers",
  "list",
  "bell",
  "search",
  "user",
] as const;

export type DeckColumnIconId = (typeof DECK_COLUMN_ICON_OPTIONS)[number];

export function isDeckColumnIcon(value: string): value is DeckColumnIconId {
  return (DECK_COLUMN_ICON_OPTIONS as readonly string[]).includes(value);
}

export interface DeckColumnSettings {
  width?: DeckColumnWidth;
  hideReplies?: boolean;
  hideReposts?: boolean;
  autoRefresh?: boolean;
  icon?: DeckColumnIconId;
  autoScrollSeconds?: number;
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

export function columnWidth(column: DeckColumn): number {
  return DECK_COLUMN_WIDTHS[column.settings?.width ?? "normal"];
}

export function columnTimelineFeed(column: DeckFeedColumn): TimelineFeed {
  switch (column.kind) {
    case "following":
      return { kind: "following" };
    case "discover":
      return { kind: "discover" };
    case "bookmarks":
      return { kind: "bookmarks" };
    case "feed":
      return { kind: "feed", uri: column.target ?? "" };
    case "likes":
      return { kind: "likes" };
    case "media":
      return { kind: "media" };
    case "replies":
      return { kind: "replies" };
    case "reposts":
      return { kind: "reposts" };
    case "author":
      return { kind: "author", actor: column.target ?? "" };
    case "list":
      return { kind: "list", uri: column.target ?? "" };
    case "author-likes":
      return { kind: "likes", actor: column.target ?? "" };
    case "author-media":
      return { kind: "media", actor: column.target ?? "" };
    case "author-replies":
      return { kind: "replies", actor: column.target ?? "" };
    case "author-reposts":
      return { kind: "reposts", actor: column.target ?? "" };
  }
}

export function defaultColumns(): DeckColumn[] {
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
  if (typeof raw.icon === "string" && isDeckColumnIcon(raw.icon)) {
    settings.icon = raw.icon;
  }
  if (
    typeof raw.autoScrollSeconds === "number" &&
    Number.isFinite(raw.autoScrollSeconds) &&
    raw.autoScrollSeconds >= 5 &&
    raw.autoScrollSeconds <= 600
  ) {
    settings.autoScrollSeconds = Math.round(raw.autoScrollSeconds);
  }
  return Object.keys(settings).length > 0 ? settings : undefined;
}

export function sanitizeColumns(value: unknown): DeckColumn[] | null {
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

export function parseStoredDeck(raw: string | null): DeckColumn[] | null {
  if (raw === null) return null;
  try {
    return sanitizeColumns(JSON.parse(raw));
  } catch {
    return null;
  }
}

export function serializeDeckColumns(columns: readonly DeckColumn[]): string {
  const persisted = columns.filter(
    (column) => column.kind !== "profile" && column.kind !== "thread",
  );
  return JSON.stringify(persisted);
}
