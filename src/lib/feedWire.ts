import {
  initialFor,
  toneFor,
  type PostAuthor,
  type PostEmbed,
  type TimelinePost,
} from "$lib/post";

export interface WireAuthor {
  did: string;
  displayName?: string | null;
  handle: string;
  avatar?: string | null;
}

export interface WirePost {
  id: string;
  author: WireAuthor;
  createdAt: string;
  text: string;
  embed?: PostEmbed | null;
  stats: { replies: number; reposts: number; likes: number };
  liked: boolean;
  reposted: boolean;
  bookmarked: boolean;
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
    initial: initialFor(name),
    tone: toneFor(author.did),
  };
}

export function mapWirePost(post: WirePost): TimelinePost {
  return {
    id: post.id,
    author: mapWireAuthor(post.author),
    createdAt: post.createdAt,
    text: post.text,
    embed: post.embed,
    stats: post.stats,
    liked: post.liked,
    reposted: post.reposted,
    bookmarked: post.bookmarked,
  };
}
