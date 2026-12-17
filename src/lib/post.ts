export type AuthorTone = "teal" | "amber" | "rose" | "ink";

export interface PostAuthor {
  did?: string;
  name: string;
  handle: string;
  avatar?: string | null;
  initial: string;
  tone: AuthorTone;
}

export interface ExternalEmbed {
  kind: "external";
  uri: string;
  title: string;
  description: string;
  source: string | null;
  readingTimeMinutes: number | null;
  article: boolean;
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

export type PostEmbed = ExternalEmbed | ImagesEmbed;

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
  text: string;
  embed?: PostEmbed | null;
  stats: PostStats;
  liked?: boolean;
  reposted?: boolean;
  bookmarked?: boolean;
  likeUri?: string | null;
  repostUri?: string | null;
}

const tones: AuthorTone[] = ["teal", "amber", "rose", "ink"];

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
