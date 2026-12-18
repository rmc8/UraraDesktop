import type { AppError } from "$lib/domain/errors";
import type { ActorFeedSummary, ActorListSummary, StarterPackSummary } from "$lib/domain/discoveryModel";
import type { ActorResult } from "$lib/domain/actorModel";
import { mapWirePost, type WirePost } from "$lib/domain/feedWire";
import type { TimelinePost } from "$lib/domain/post";
import type { TimelineFeed } from "$lib/domain/timelineFeed";

export type ProfilePostTab =
  | "posts"
  | "media"
  | "videos"
  | "replies"
  | "reposts"
  | "likes";
export type ProfileExtrasTab = "feeds" | "lists" | "starterPacks";
export type ProfileTab = ProfilePostTab | ProfileExtrasTab;

export const profileTabs: ProfileTab[] = [
  "posts",
  "media",
  "videos",
  "replies",
  "reposts",
  "likes",
  "feeds",
  "lists",
  "starterPacks",
];

export function isProfileExtrasTab(tab: ProfileTab): tab is ProfileExtrasTab {
  return tab === "feeds" || tab === "lists" || tab === "starterPacks";
}

export interface ProfileLinkSummary {
  uri: string;
  cid: string;
  url: string;
  title?: string | null;
  icon?: string | null;
}

export interface KnownFollowersSummary {
  count: number;
  followers: ActorResult[];
}

export interface ActivitySubscriptionSummary {
  post: boolean;
  reply: boolean;
}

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
  links?: ProfileLinkSummary[];
  verified?: boolean;
  knownFollowers?: KnownFollowersSummary | null;
  followedBy?: string | null;
  activitySubscription?: ActivitySubscriptionSummary | null;
  allowActivitySubscriptions?: string | null;
  liveStatus?: {
    uri?: string | null;
    title?: string | null;
    url?: string | null;
    expiresAt?: string | null;
  } | null;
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
  feeds: ActorFeedSummary[];
  lists: ActorListSummary[];
  starterPacks: StarterPackSummary[];
  tab: ProfileTab;
  tabStatus: "idle" | "loading" | "ready" | "error";
  tabError: AppError | null;
  cursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
  pendingFollow: boolean;
  followError: AppError | null;
  activityPending: boolean;
  activityError: AppError | null;
  searchQuery: string;
  searchSubmitted: string;
  searchStatus: "idle" | "loading" | "ready" | "error";
  searchPosts: TimelinePost[];
  searchCursor: string | null;
  searchLoadingMore: boolean;
  searchError: AppError | null;
  searchLoadMoreError: AppError | null;
}

export function emptyProfileState(): ProfileState {
  return {
    actor: null,
    status: "idle",
    profile: null,
    standardSite: [],
    posts: [],
    feeds: [],
    lists: [],
    starterPacks: [],
    tab: "posts",
    tabStatus: "idle",
    tabError: null,
    cursor: null,
    loadingMore: false,
    error: null,
    loadMoreError: null,
    pendingFollow: false,
    followError: null,
    activityPending: false,
    activityError: null,
    searchQuery: "",
    searchSubmitted: "",
    searchStatus: "idle",
    searchPosts: [],
    searchCursor: null,
    searchLoadingMore: false,
    searchError: null,
    searchLoadMoreError: null,
  };
}

export function resetProfileState(state: ProfileState): void {
  state.actor = null;
  state.status = "idle";
  state.profile = null;
  state.standardSite = [];
  state.posts = [];
  state.feeds = [];
  state.lists = [];
  state.starterPacks = [];
  state.tab = "posts";
  state.tabStatus = "idle";
  state.tabError = null;
  state.cursor = null;
  state.loadingMore = false;
  state.error = null;
  state.loadMoreError = null;
  state.pendingFollow = false;
  state.followError = null;
  state.activityPending = false;
  state.activityError = null;
  state.searchQuery = "";
  state.searchSubmitted = "";
  state.searchStatus = "idle";
  state.searchPosts = [];
  state.searchCursor = null;
  state.searchLoadingMore = false;
  state.searchError = null;
  state.searchLoadMoreError = null;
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
  tab: Exclude<ProfilePostTab, "posts" | "videos">,
): TimelineFeed {
  return { kind: tab, actor };
}
