import type { TimelineFeed } from "$lib/domain/timelineFeed";

export type DeckFeedBuiltInKind =
  | "following"
  | "discover"
  | "bookmarks"
  | "likes"
  | "media"
  | "videos"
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
  | "thread"
  | "topic";

export const DECK_COLUMN_WIDTH_MIN = 240;
export const DECK_COLUMN_WIDTH_MAX = 640;
export const DECK_COLUMN_WIDTH_STEP = 10;
export const DECK_COLUMN_WIDTH_DEFAULT = 340;

/** Legacy preset names mapped to pixel widths for stored settings. */
const LEGACY_COLUMN_WIDTHS: Record<string, number> = {
  narrow: 300,
  normal: DECK_COLUMN_WIDTH_DEFAULT,
  wide: 420,
};

export function clampColumnWidth(width: number): number {
  return Math.min(
    DECK_COLUMN_WIDTH_MAX,
    Math.max(DECK_COLUMN_WIDTH_MIN, Math.round(width)),
  );
}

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
  "star",
  "flame",
  "users",
  "hash",
  "music",
  "film",
  "newspaper",
  "calendar",
  "book-open",
  "sparkles",
] as const;

export type DeckColumnIconId = (typeof DECK_COLUMN_ICON_OPTIONS)[number];

export function isDeckColumnIcon(value: string): value is DeckColumnIconId {
  return (DECK_COLUMN_ICON_OPTIONS as readonly string[]).includes(value);
}

export const DECK_AUTO_REFRESH_OPTIONS = [
  0, 10, 20, 30, 60, 300, 600, 1800,
] as const;

export type DeckDisplayMode = "columns" | "tiles";

export type RepostHideLevel = "all" | "many" | "soso" | "less" | "none";
export type ReplyHideLevel = "all" | "following" | "me";

export const REPOST_HIDE_LEVELS: readonly RepostHideLevel[] = [
  "all",
  "many",
  "soso",
  "less",
  "none",
];

export const REPLY_HIDE_LEVELS: readonly ReplyHideLevel[] = [
  "all",
  "following",
  "me",
];

export interface DeckColumnSettings {
  /** Column width in pixels (clamped to the supported range). */
  width?: number;
  hideReplies?: boolean;
  hideReposts?: boolean;
  /** Share of reposts to display for this column. */
  hideRepost?: RepostHideLevel;
  /** Which replies to display for this column. */
  hideReply?: ReplyHideLevel;
  /** Keep reposted replies visible even when replies are filtered. */
  showRepostedReply?: boolean;
  /** Hide posts that quote another post. */
  hideQuote?: boolean;
  /** Legacy boolean kept for backward compatibility; false maps to off. */
  autoRefresh?: boolean;
  /**
   * Refresh interval in seconds; 0 disables automatic refresh. -1 enables
   * realtime streaming for following columns.
   */
  autoRefreshSeconds?: number;
  icon?: DeckColumnIconId;
  autoScrollSeconds?: number;
  /** Number of media tiles per row in media columns (1-3). */
  mediaColumns?: 1 | 2 | 3;
  /** Whether the column language filter below is active. */
  languageFilterEnabled?: boolean;
  /** Optional language filter for this column, e.g. "ja,en". */
  languageFilter?: string;
  /** Show only notifications that were unread when loaded. */
  onlyShowUnread?: boolean;
  /** Hide the notification count in the column header. */
  hideCounts?: boolean;
  /** Request priority (following-only) notifications from the API. */
  notificationPriority?: boolean;
}

export interface DeckWorkspace {
  id: string;
  name: string;
  columns: DeckColumn[];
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
  | (DeckColumnBase & { kind: "thread"; target: string })
  | (DeckColumnBase & { kind: "topic"; target: string });

export type DeckFeedColumn = Extract<DeckColumn, { kind: DeckFeedKind }>;
export type DeckUtilityColumn = Extract<DeckColumn, { kind: DeckUtilityKind }>;
export type DeckProfileColumn = Extract<DeckColumn, { kind: "profile" }>;
export type DeckThreadColumn = Extract<DeckColumn, { kind: "thread" }>;
export type DeckTopicColumn = Extract<DeckColumn, { kind: "topic" }>;

export function isDeckFeedColumn(column: DeckColumn): column is DeckFeedColumn {
  return (
    column.kind === "following" ||
    column.kind === "discover" ||
    column.kind === "bookmarks" ||
    column.kind === "likes" ||
    column.kind === "media" ||
    column.kind === "videos" ||
    column.kind === "replies" ||
    column.kind === "reposts" ||
    isDeckTargetFeedKind(column.kind)
  );
}

export function columnWidth(column: DeckColumn): number {
  return clampColumnWidth(
    column.settings?.width ?? DECK_COLUMN_WIDTH_DEFAULT,
  );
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
    case "videos":
      return { kind: "video" };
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
    value === "videos" ||
    value === "replies" ||
    value === "reposts" ||
    value === "feed" ||
    value === "author" ||
    value === "list" ||
    isDeckTargetFeedKind(value) ||
    value === "notifications" ||
    value === "messages" ||
    value === "search" ||
    value === "topic"
  );
}

function sanitizeSettings(value: unknown): DeckColumnSettings | undefined {
  if (!value || typeof value !== "object") return undefined;
  const raw = value as Record<string, unknown>;
  const settings: DeckColumnSettings = {};
  if (typeof raw.width === "string" && raw.width in LEGACY_COLUMN_WIDTHS) {
    settings.width = LEGACY_COLUMN_WIDTHS[raw.width]!;
  } else if (typeof raw.width === "number" && Number.isFinite(raw.width)) {
    settings.width = clampColumnWidth(raw.width);
  }
  for (const key of [
    "hideReplies",
    "hideReposts",
    "showRepostedReply",
    "hideQuote",
    "autoRefresh",
    "onlyShowUnread",
    "hideCounts",
    "notificationPriority",
  ] as const) {
    if (typeof raw[key] === "boolean") settings[key] = raw[key];
  }
  if (
    typeof raw.hideRepost === "string" &&
    (REPOST_HIDE_LEVELS as readonly string[]).includes(raw.hideRepost)
  ) {
    settings.hideRepost = raw.hideRepost as RepostHideLevel;
  }
  if (
    typeof raw.hideReply === "string" &&
    (REPLY_HIDE_LEVELS as readonly string[]).includes(raw.hideReply)
  ) {
    settings.hideReply = raw.hideReply as ReplyHideLevel;
  }
  if (typeof raw.languageFilterEnabled === "boolean") {
    settings.languageFilterEnabled = raw.languageFilterEnabled;
  }
  if (
    typeof raw.autoRefreshSeconds === "number" &&
    Number.isFinite(raw.autoRefreshSeconds) &&
    (raw.autoRefreshSeconds === -1 ||
      (raw.autoRefreshSeconds >= 0 && raw.autoRefreshSeconds <= 3600))
  ) {
    settings.autoRefreshSeconds = Math.round(raw.autoRefreshSeconds);
  } else if (raw.autoRefresh === false) {
    settings.autoRefreshSeconds = 0;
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
  if (
    raw.mediaColumns === 1 ||
    raw.mediaColumns === 2 ||
    raw.mediaColumns === 3
  ) {
    settings.mediaColumns = raw.mediaColumns;
  }
  if (typeof raw.languageFilter === "string") {
    const languages = raw.languageFilter
      .split(",")
      .map((item) => item.trim().toLowerCase())
      .filter((item) => /^[a-z]{2,3}(-[a-z0-9]{2,8})?$/.test(item));
    if (languages.length > 0) {
      settings.languageFilter = languages.join(",");
      if (settings.languageFilterEnabled === undefined) {
        settings.languageFilterEnabled = true;
      }
    }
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
    if (isDeckTargetFeedKind(kind) || kind === "topic") {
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

export interface StoredDeckWorkspaces {
  workspaces: DeckWorkspace[];
  activeId: string;
}

export function parseStoredWorkspaces(
  raw: string | null,
): StoredDeckWorkspaces | null {
  if (raw === null) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    if (Array.isArray(parsed)) {
      const columns = sanitizeColumns(parsed);
      if (!columns) return null;
      return {
        workspaces: [{ id: "default", name: "", columns }],
        activeId: "default",
      };
    }
    if (!parsed || typeof parsed !== "object") return null;
    const data = parsed as Record<string, unknown>;
    const rawDecks = data.workspaces;
    if (!Array.isArray(rawDecks)) return null;
    const seen = new Set<string>();
    const workspaces: DeckWorkspace[] = [];
    for (const item of rawDecks) {
      if (!item || typeof item !== "object") continue;
      const { id, name, columns } = item as Record<string, unknown>;
      if (typeof id !== "string" || !id || seen.has(id)) continue;
      const parsedColumns = sanitizeColumns(columns);
      if (!parsedColumns) continue;
      seen.add(id);
      workspaces.push({
        id,
        name: typeof name === "string" ? name.trim().slice(0, 60) : "",
        columns: parsedColumns,
      });
    }
    if (workspaces.length === 0) return null;
    const activeId =
      typeof data.activeId === "string" &&
      workspaces.some((workspace) => workspace.id === data.activeId)
        ? data.activeId
        : workspaces[0]!.id;
    return { workspaces, activeId };
  } catch {
    return null;
  }
}

export function serializeWorkspaces(
  workspaces: readonly DeckWorkspace[],
  activeId: string,
): string {
  return JSON.stringify({
    workspaces: workspaces.map((workspace) => ({
      id: workspace.id,
      name: workspace.name,
      columns: JSON.parse(serializeDeckColumns(workspace.columns)),
    })),
    activeId,
  });
}
