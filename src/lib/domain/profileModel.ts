import type { AppError } from "$lib/domain/errors";
import { mapWirePost, type WirePost } from "$lib/domain/feedWire";
import type { TimelinePost } from "$lib/domain/post";
import type { TimelineFeed } from "$lib/domain/timelineFeed";

export type ProfileTab = "posts" | "media" | "replies" | "reposts" | "likes";

export const profileTabs: ProfileTab[] = [
  "posts",
  "media",
  "replies",
  "reposts",
  "likes",
];

export interface ProfileSummary {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  banner?: string | null;
  description?: string | null;
  following?: string | null;
  muted?: boolean | null;
  blockedBy?: boolean | null;
  blocking?: string | null;
  pronouns?: string | null;
  createdAt?: string | null;
  pinnedPost?: string | null;
  followers: number;
  follows: number;
  posts: number;
}

export interface StandardSiteArticle {
  uri: string;
  title: string;
  url: string;
  siteUri: string;
  siteName?: string | null;
  description?: string | null;
  publishedAt?: string | null;
}

export type ProfileStatus = "idle" | "loading" | "ready" | "error";

export interface ProfileState {
  actor: string | null;
  status: ProfileStatus;
  profile: ProfileSummary | null;
  standardSite: StandardSiteArticle[];
  posts: TimelinePost[];
  tab: ProfileTab;
  tabStatus: "idle" | "loading" | "ready" | "error";
  tabError: AppError | null;
  cursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
  pendingFollow: boolean;
  followError: AppError | null;
}

export function emptyProfileState(): ProfileState {
  return {
    actor: null,
    status: "idle",
    profile: null,
    standardSite: [],
    posts: [],
    tab: "posts",
    tabStatus: "idle",
    tabError: null,
    cursor: null,
    loadingMore: false,
    error: null,
    loadMoreError: null,
    pendingFollow: false,
    followError: null,
  };
}

export function resetProfileState(state: ProfileState): void {
  state.actor = null;
  state.status = "idle";
  state.profile = null;
  state.standardSite = [];
  state.posts = [];
  state.tab = "posts";
  state.tabStatus = "idle";
  state.tabError = null;
  state.cursor = null;
  state.loadingMore = false;
  state.error = null;
  state.loadMoreError = null;
  state.pendingFollow = false;
  state.followError = null;
}

export function uniquePosts(posts: WirePost[]): TimelinePost[] {
  const seen = new Set<string>();
  const result: TimelinePost[] = [];
  for (const post of posts) {
    const mapped = mapWirePost(post);
    if (seen.has(mapped.id)) continue;
    seen.add(mapped.id);
    result.push(mapped);
  }
  return result;
}

export function profileTabFeed(
  actor: string,
  tab: Exclude<ProfileTab, "posts">,
): TimelineFeed {
  return { kind: tab, actor };
}
