import {
  initialFor,
  toneFor,
  type ExternalEmbed,
  type ImagesEmbed,
  type PostAuthor,
  type PostEmbed,
  type PostFacet,
  type QuotedCollection,
  type QuotedPost,
  type QuoteUnavailable,
  type TimelinePost,
  type VideoEmbed,
} from "$lib/domain/post";

export interface WireAuthor {
  did: string;
  displayName?: string | null;
  handle: string;
  avatar?: string | null;
  verified?: boolean;
}

export interface WireQuotedPost {
  uri: string;
  cid?: string | null;
  author: WireAuthor;
  text: string;
  facets?: PostFacet[] | null;
  createdAt?: string | null;
  editedAt?: string | null;
  media?: WireExternalEmbed | ImagesEmbed | VideoEmbed | null;
}

interface WireRecordEmbed {
  kind: "record";
  record?: WireQuotedPost | null;
  collection?: QuotedCollection | null;
  unavailable?: QuoteUnavailable | null;
}

interface WireRecordWithMediaEmbed {
  kind: "recordWithMedia";
  record?: WireQuotedPost | null;
  collection?: QuotedCollection | null;
  unavailable?: QuoteUnavailable | null;
  media: WireExternalEmbed | ImagesEmbed | VideoEmbed;
}

type WireExternalEmbed = Omit<ExternalEmbed, "kind"> & { kind: "external" };

export type WireEmbed =
  | WireExternalEmbed
  | ImagesEmbed
  | VideoEmbed
  | WireRecordEmbed
  | WireRecordWithMediaEmbed;

export interface WirePost {
  id: string;
  cid?: string;
  author: WireAuthor;
  createdAt: string;
  indexedAt?: string | null;
  editedAt?: string | null;
  text: string;
  langs?: string[] | null;
  via?: string | null;
  facets?: PostFacet[] | null;
  embed?: WireEmbed | null;
  labels?: string[];
  stats: { replies: number; reposts: number; likes: number };
  liked: boolean;
  reposted: boolean;
  bookmarked: boolean;
  replyDisabled?: boolean;
  isReply?: boolean;
  isRepost?: boolean;
  replyParentDid?: string | null;
  replyParentHandle?: string | null;
  replyParentFollowing?: boolean;
  repostedByDid?: string | null;
  repostedBy?: string | null;
  repostedByName?: string | null;
  likeUri?: string | null;
  repostUri?: string | null;
  quotedCid?: string | null;
}

export interface WireTimelinePage {
  posts: WirePost[];
  cursor?: string | null;
}

export function mapWireAuthor(author: WireAuthor): PostAuthor {
  const name = author.displayName?.trim() || author.handle;
  return {
    did: author.did,
    name,
    handle: author.handle,
    avatar: author.avatar,
    verified: author.verified,
    initial: initialFor(name),
    tone: toneFor(author.did),
  };
}

function mapWireQuotedPost(quoted: WireQuotedPost): QuotedPost {
  return {
    uri: quoted.uri,
    cid: quoted.cid,
    author: mapWireAuthor(quoted.author),
    text: quoted.text,
    facets: quoted.facets,
    createdAt: quoted.createdAt,
    editedAt: quoted.editedAt,
    media: quoted.media
      ? (mapWireMedia(quoted.media) as QuotedPost["media"])
      : quoted.media,
  };
}

function mapWireMedia(
  embed: WireExternalEmbed | ImagesEmbed | VideoEmbed,
): ExternalEmbed | ImagesEmbed | VideoEmbed {
  return embed;
}

export function mapWireEmbed(
  embed: WireEmbed | null | undefined,
): PostEmbed | null | undefined {
  if (!embed) return embed;
  switch (embed.kind) {
    case "record":
      return {
        kind: "record",
        unavailable: embed.unavailable,
        record: embed.record ? mapWireQuotedPost(embed.record) : embed.record,
        collection: embed.collection,
      };
    case "recordWithMedia":
      return {
        kind: "recordWithMedia",
        unavailable: embed.unavailable,
        record: embed.record ? mapWireQuotedPost(embed.record) : embed.record,
        collection: embed.collection,
        media: mapWireMedia(embed.media),
      };
    default:
      return mapWireMedia(embed);
  }
}

export function mapWirePost(post: WirePost): TimelinePost {
  return {
    id: post.id,
    cid: post.cid,
    author: mapWireAuthor(post.author),
    createdAt: post.createdAt,
    indexedAt: post.indexedAt ?? null,
    editedAt: post.editedAt ?? null,
    text: post.text,
    langs: post.langs,
    via: post.via,
    facets: post.facets,
    embed: mapWireEmbed(post.embed),
    labels: post.labels,
    stats: post.stats,
    liked: post.liked,
    reposted: post.reposted,
    bookmarked: post.bookmarked,
    replyDisabled: post.replyDisabled,
    isReply: post.isReply,
    isRepost: post.isRepost,
    replyParentDid: post.replyParentDid ?? null,
    replyParentHandle: post.replyParentHandle ?? null,
    replyParentFollowing: post.replyParentFollowing ?? false,
    repostedByDid: post.repostedByDid ?? null,
    repostedBy: post.repostedBy ?? null,
    repostedByName: post.repostedByName ?? null,
    likeUri: post.likeUri,
    repostUri: post.repostUri,
    quotedCid: post.quotedCid ?? null,
  };
}
