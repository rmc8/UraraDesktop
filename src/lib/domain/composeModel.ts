export type ComposeMode = "new" | "reply" | "quote";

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

export interface PublishOptions {
  images?: ComposeImage[];
  replyRoot?: PostRef;
  replyParent?: PostRef;
  poll?: ComposePoll;
}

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
  poll?: ComposePoll | null;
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
    return {
      text: typeof data.text === "string" ? data.text : "",
      images,
      threadRoot: storedRef(data.threadRoot),
      threadParent: storedRef(data.threadParent),
      threadActive: Boolean(data.threadActive),
      poll,
    };
  } catch {
    return { text: raw };
  }
}
