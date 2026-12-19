export type AuthorTone = "teal" | "amber" | "rose" | "ink";

export interface PostAuthor {
  did?: string;
  name: string;
  handle: string;
  avatar?: string | null;
  verified?: boolean;
  initial: string;
  tone: AuthorTone;
}

export type StandardSiteKind = "document" | "publication";

export interface StandardSiteInfo {
  kind: StandardSiteKind;
  subjectUri: string;
  count: number;
  reactionUri?: string | null;
}

export interface ExternalEmbed {
  kind: "external";
  uri: string;
  title: string;
  description: string;
  source: string | null;
  readingTimeMinutes: number | null;
  thumb?: string | null;
  article: boolean;
  standardSite?: StandardSiteInfo | null;
}

export interface PostImage {
  url: string;
  alt: string;
  width?: number | null;
  height?: number | null;
}

export interface ImagesEmbed {
  kind: "images";
  images: PostImage[];
}

export interface VideoEmbed {
  kind: "video";
  playlist: string;
  thumbnail?: string | null;
  alt?: string | null;
  width?: number | null;
  height?: number | null;
}

export type PostFacet =
  | { kind: "link"; start: number; end: number; uri: string }
  | { kind: "mention"; start: number; end: number; did: string }
  | { kind: "tag"; start: number; end: number; tag: string };

export interface QuotedPost {
  uri: string;
  cid?: string | null;
  author: PostAuthor;
  text: string;
  facets?: PostFacet[] | null;
  createdAt?: string | null;
  editedAt?: string | null;
  media?: ExternalEmbed | ImagesEmbed | VideoEmbed | null;
}

export type QuotedCollectionKind = "feed" | "list" | "starterPack";

export interface QuotedCollection {
  kind: QuotedCollectionKind;
  uri: string;
  name: string;
  description?: string | null;
  creatorHandle: string;
  creatorName?: string | null;
  creatorAvatar?: string | null;
  avatar?: string | null;
  count?: number | null;
}

export type QuoteUnavailable =
  | "blocked"
  | "detached"
  | "notFound"
  | "unsupported";

export interface RecordEmbed {
  kind: "record";
  record?: QuotedPost | null;
  collection?: QuotedCollection | null;
  unavailable?: QuoteUnavailable | null;
}

export interface RecordWithMediaEmbed {
  kind: "recordWithMedia";
  record?: QuotedPost | null;
  collection?: QuotedCollection | null;
  unavailable?: QuoteUnavailable | null;
  media: ExternalEmbed | ImagesEmbed | VideoEmbed;
}

export type PostEmbed =
  | ExternalEmbed
  | ImagesEmbed
  | VideoEmbed
  | RecordEmbed
  | RecordWithMediaEmbed;

export interface PostStats {
  replies: number;
  reposts: number;
  likes: number;
}

export interface TimelinePost {
  id: string;
  cid?: string;
  author: PostAuthor;
  createdAt: string;
  indexedAt?: string | null;
  editedAt?: string | null;
  text: string;
  langs?: string[] | null;
  via?: string | null;
  facets?: PostFacet[] | null;
  embed?: PostEmbed | null;
  labels?: string[];
  stats: PostStats;
  liked?: boolean;
  reposted?: boolean;
  bookmarked?: boolean;
  replyDisabled?: boolean;
  isReply?: boolean;
  isRepost?: boolean;
  /** Author DID of the parent post when the feed supplied reply context. */
  replyParentDid?: string | null;
  /** Author handle of the parent post when the feed supplied reply context. */
  replyParentHandle?: string | null;
  /** Whether the active account follows the parent post's author. */
  replyParentFollowing?: boolean;
  /** DID of the account that reposted this post when the feed supplied it. */
  repostedByDid?: string | null;
  repostedBy?: string | null;
  repostedByName?: string | null;
  likeUri?: string | null;
  repostUri?: string | null;
  /** CID of the quoted record stored in this post's record embed. */
  quotedCid?: string | null;
  /** Locally inserted post waiting to be replaced by the server copy. */
  optimistic?: boolean;
}

const tones: AuthorTone[] = ["teal", "amber", "rose", "ink"];

const avatarColors: Record<AuthorTone, string> = {
  teal: "#2d7a73",
  amber: "#8f5a25",
  rose: "#99514f",
  ink: "#454b57",
};

export function avatarColor(tone: AuthorTone): string {
  return avatarColors[tone];
}

export function toneFor(seed: string): AuthorTone {
  let hash = 0;
  for (const char of seed) {
    hash = (hash * 31 + (char.codePointAt(0) ?? 0)) % 9973;
  }
  return tones[Math.abs(hash) % tones.length];
}

export function initialFor(name: string): string {
  const first = [...name.trim()][0];
  return first ? first.toUpperCase() : "U";
}

export function hostOf(uri: string): string {
  try {
    return new URL(uri).hostname.replace(/^www\./, "");
  } catch {
    return "";
  }
}

/** Web URL used when sharing or opening a post outside the app. */
export function postWebUrl(post: {
  id: string;
  author: { handle: string };
}): string {
  const rkey = post.id.split("/").at(-1) ?? "";
  return `https://bsky.app/profile/${encodeURIComponent(post.author.handle)}/post/${encodeURIComponent(rkey)}`;
}
