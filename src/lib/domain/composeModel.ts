export type ComposeMode = "new" | "reply" | "quote";

export type ReplyRestriction = "everyone" | "following" | "mentioned" | "nobody";

export const REPLY_RESTRICTIONS: {
  id: ReplyRestriction;
  labelKey: string;
}[] = [
  { id: "everyone", labelKey: "compose.replyRestriction.everyone" },
  { id: "following", labelKey: "compose.replyRestriction.following" },
  { id: "mentioned", labelKey: "compose.replyRestriction.mentioned" },
  { id: "nobody", labelKey: "compose.replyRestriction.nobody" },
];

export const LANGUAGE_OPTIONS: { id: string; labelKey: string }[] = [
  { id: "", labelKey: "compose.lang.auto" },
  { id: "ja", labelKey: "compose.lang.ja" },
  { id: "en", labelKey: "compose.lang.en" },
  { id: "ko", labelKey: "compose.lang.ko" },
  { id: "zh", labelKey: "compose.lang.zh" },
  { id: "de", labelKey: "compose.lang.de" },
  { id: "es", labelKey: "compose.lang.es" },
  { id: "fr", labelKey: "compose.lang.fr" },
  { id: "pt", labelKey: "compose.lang.pt" },
];

export interface PostRef {
  uri: string;
  cid: string;
}

/** Base64-encoded image attachment passed to the `create_post` command. */
export interface ComposeImage {
  data: string;
  mimeType: string;
  alt: string;
  width?: number;
  height?: number;
}

export type PollDuration = "1h" | "6h" | "12h" | "1d" | "3d" | "7d";

export interface ComposePoll {
  options: string[];
  duration: PollDuration;
}

export interface ComposePollPayload {
  options: string[];
  endsAt: string;
}

export interface CreatedPost extends PostRef {
  pollUrl?: string | null;
}

/** Base64-encoded video attachment passed to the `create_post` command. */
export interface ComposeVideo {
  data: string;
  mimeType: string;
  alt: string;
  width?: number;
  height?: number;
}

/** Strong reference attached to a Standard.site link card. */
export interface LinkAssociatedRef {
  uri: string;
  cid: string;
}

/** Link card (external embed) passed to the `create_post` command. */
export interface ComposeExternal {
  uri: string;
  title: string;
  description: string;
  thumbUrl?: string | null;
  associatedRefs?: LinkAssociatedRef[];
}

export interface PublishOptions {
  images?: ComposeImage[];
  video?: ComposeVideo;
  external?: ComposeExternal;
  replyRoot?: PostRef;
  replyParent?: PostRef;
  poll?: ComposePoll;
  langs?: string[];
  replyRestriction?: ReplyRestriction;
  allowQuotes?: boolean;
  selfLabels?: string[];
}

export const SELF_LABEL_VALUES = [
  "porn",
  "sexual",
  "nudity",
  "graphic-media",
  "violence",
  "hate",
  "spam",
] as const;

export type SelfLabelValue = (typeof SELF_LABEL_VALUES)[number];

export const SELF_LABEL_OPTIONS: {
  id: SelfLabelValue;
  labelKey: string;
}[] = [
  { id: "porn", labelKey: "compose.selfLabel.porn" },
  { id: "sexual", labelKey: "compose.selfLabel.sexual" },
  { id: "nudity", labelKey: "compose.selfLabel.nudity" },
  { id: "graphic-media", labelKey: "compose.selfLabel.graphicMedia" },
  { id: "violence", labelKey: "compose.selfLabel.violence" },
  { id: "hate", labelKey: "compose.selfLabel.hate" },
  { id: "spam", labelKey: "compose.selfLabel.spam" },
];

export const QUOTE_RESTRICTIONS: {
  id: boolean;
  labelKey: string;
}[] = [
  { id: true, labelKey: "compose.quotesEveryone" },
  { id: false, labelKey: "compose.quotesNobody" },
];

export const POLL_MAX_OPTIONS = 4;

export const POLL_DURATIONS: {
  id: PollDuration;
  labelKey: string;
  hours: number;
}[] = [
  { id: "1h", labelKey: "compose.pollDuration1h", hours: 1 },
  { id: "6h", labelKey: "compose.pollDuration6h", hours: 6 },
  { id: "12h", labelKey: "compose.pollDuration12h", hours: 12 },
  { id: "1d", labelKey: "compose.pollDuration1d", hours: 24 },
  { id: "3d", labelKey: "compose.pollDuration3d", hours: 72 },
  { id: "7d", labelKey: "compose.pollDuration7d", hours: 168 },
];

export function pollEndsAt(
  duration: PollDuration,
  now: number = Date.now(),
): string {
  const option = POLL_DURATIONS.find((item) => item.id === duration);
  const hours = option?.hours ?? 24;
  return new Date(now + hours * 60 * 60 * 1000).toISOString();
}

/**
 * Insert a URL at the current selection, adding spaces when it would touch
 * surrounding non-whitespace text so URL facet detection stays reliable.
 */
export function insertLinkText(
  text: string,
  selectionStart: number,
  selectionEnd: number,
  url: string,
): { text: string; cursor: number } | null {
  const value = url.trim();
  if (!value) return null;
  const start = Math.max(0, Math.min(text.length, selectionStart));
  const end = Math.max(start, Math.min(text.length, selectionEnd));
  const before = text.slice(0, start);
  const after = text.slice(end);
  const prefix = before.length > 0 && !/\s$/.test(before) ? " " : "";
  const suffix = after.length > 0 && !/^\s/.test(after) ? " " : "";
  return {
    text: `${before}${prefix}${value}${suffix}${after}`,
    cursor: (before + prefix + value).length,
  };
}

/**
 * Split text into thread-sized chunks no longer than maxLength code points.
 * Breaks prefer paragraph, then line, then whitespace boundaries, and fall
 * back to a hard cut when a single token is too long.
 */
export function splitThreadText(text: string, maxLength = 300): string[] {
  const limit = Math.max(1, Math.floor(maxLength));
  const normalized = text.trim();
  if (!normalized) return [];
  const chars = [...normalized];
  if (chars.length <= limit) return [normalized];
  const chunks: string[] = [];
  let start = 0;
  while (start < chars.length) {
    const end = Math.min(start + limit, chars.length);
    if (end === chars.length) {
      const chunk = chars.slice(start, end).join("").trim();
      if (chunk) chunks.push(chunk);
      break;
    }
    let cut = -1;
    for (let index = end - 1; index > start; index -= 1) {
      if (chars[index] === "\n" && chars[index - 1] === "\n") {
        cut = index - 1;
        break;
      }
    }
    if (cut <= start) {
      for (let index = end - 1; index > start; index -= 1) {
        if (chars[index] === "\n") {
          cut = index;
          break;
        }
      }
    }
    if (cut <= start) {
      for (let index = end - 1; index > start; index -= 1) {
        if (/\s/.test(chars[index] ?? "")) {
          cut = index;
          break;
        }
      }
    }
    if (cut <= start) cut = end;
    const chunk = chars.slice(start, cut).join("").trim();
    if (chunk) chunks.push(chunk);
    start = cut;
    while (start < chars.length && /\s/.test(chars[start] ?? "")) start += 1;
  }
  return chunks;
}

export interface StoredDraftImage {
  dataUrl: string;
  mimeType: string;
  alt: string;
  width?: number;
  height?: number;
}

export interface StoredDraft {
  text: string;
  images?: StoredDraftImage[];
  threadRoot?: PostRef | null;
  threadParent?: PostRef | null;
  threadActive?: boolean;
  /** Additional text-only posts appended to the draft as a thread. */
  threadPosts?: string[];
  poll?: ComposePoll | null;
  langs?: string[];
  replyRestriction?: ReplyRestriction;
  allowQuotes?: boolean;
  selfLabels?: string[];
}

function storedImage(value: unknown): StoredDraftImage | null {
  if (!value || typeof value !== "object") return null;
  const raw = value as Record<string, unknown>;
  if (typeof raw.dataUrl !== "string" || typeof raw.mimeType !== "string") {
    return null;
  }
  return {
    dataUrl: raw.dataUrl,
    mimeType: raw.mimeType,
    alt: typeof raw.alt === "string" ? raw.alt : "",
    width: typeof raw.width === "number" ? raw.width : undefined,
    height: typeof raw.height === "number" ? raw.height : undefined,
  };
}

function storedRef(value: unknown): PostRef | null {
  if (!value || typeof value !== "object") return null;
  const raw = value as Record<string, unknown>;
  return typeof raw.uri === "string" && typeof raw.cid === "string"
    ? { uri: raw.uri, cid: raw.cid }
    : null;
}

/** Parse a stored draft, keeping compatibility with legacy plain-text drafts. */
export function parseStoredDraft(raw: string | null): StoredDraft {
  if (!raw) return { text: "" };
  try {
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed === "string") return { text: parsed };
    if (!parsed || typeof parsed !== "object") return { text: raw };
    const data = parsed as Record<string, unknown>;
    const images = Array.isArray(data.images)
      ? data.images
          .map(storedImage)
          .filter((image): image is StoredDraftImage => image !== null)
      : [];
    const poll =
      data.poll && typeof data.poll === "object"
        ? (data.poll as ComposePoll)
        : null;
    const langs = Array.isArray(data.langs)
      ? data.langs.filter((item): item is string => typeof item === "string")
      : undefined;
    const replyRestriction = (["everyone", "following", "mentioned", "nobody"] as const).includes(
      data.replyRestriction as ReplyRestriction,
    )
      ? (data.replyRestriction as ReplyRestriction)
      : undefined;
    const allowQuotes =
      typeof data.allowQuotes === "boolean" ? data.allowQuotes : undefined;
    const selfLabels = Array.isArray(data.selfLabels)
      ? data.selfLabels.filter(
          (item): item is string =>
            typeof item === "string" &&
            (SELF_LABEL_VALUES as readonly string[]).includes(item),
        )
      : undefined;
    const threadPosts = Array.isArray(data.threadPosts)
      ? data.threadPosts
          .filter((item): item is string => typeof item === "string")
          .slice(0, 24)
      : undefined;
    return {
      text: typeof data.text === "string" ? data.text : "",
      images,
      threadRoot: storedRef(data.threadRoot),
      threadParent: storedRef(data.threadParent),
      threadActive: Boolean(data.threadActive),
      threadPosts,
      poll,
      langs,
      replyRestriction,
      allowQuotes,
      selfLabels,
    };
  } catch {
    return { text: raw };
  }
}
