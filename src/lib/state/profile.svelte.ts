import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import {
  mapWirePost,
  type WirePost,
  type WireTimelinePage,
} from "$lib/domain/feedWire";
import type { TimelinePost } from "$lib/domain/post";
import type { TimelineFeed } from "$lib/state/timeline.svelte";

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

function emptyProfileState(): ProfileState {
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

function resetProfileState(state: ProfileState): void {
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

/** Profile shown by the full-screen profile view. */
export const profileState = $state<ProfileState>(emptyProfileState());

const columnStates = $state<Record<string, ProfileState>>({});

export function createProfileColumnState(columnId: string): void {
  columnStates[columnId] = emptyProfileState();
}

export function profileColumnState(columnId: string): ProfileState {
  const existing = columnStates[columnId];
  if (existing) return existing;
  const created = emptyProfileState();
  columnStates[columnId] = created;
  return created;
}

export function removeProfileColumnState(columnId: string): void {
  delete columnStates[columnId];
}

async function fetchProfileInto(
  state: ProfileState,
  actor: string,
  force: boolean,
): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (!force && state.actor === actor && state.status === "ready") {
    return;
  }
  if (state.actor === actor && state.status === "loading") return;

  const selection = auth.selection;
  state.actor = actor;
  state.status = "loading";
  state.profile = null;
  state.standardSite = [];
  state.posts = [];
  state.tab = "posts";
  state.tabStatus = "loading";
  state.tabError = null;
  state.cursor = null;
  state.loadingMore = false;
  state.error = null;
  state.loadMoreError = null;
  state.pendingFollow = false;
  state.followError = null;

  try {
    const articlesPromise = invoke<StandardSiteArticle[]>(
      "list_standard_site_articles",
      { actor },
    ).catch(() => []);
    const [profile, page] = await Promise.all([
      invoke<ProfileSummary>("get_profile", { actor }),
      invoke<WireTimelinePage>("get_author_feed", { actor, cursor: null }),
    ]);
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      state.actor !== actor
    ) {
      return;
    }
    state.profile = profile;
    state.posts = uniquePosts(page.posts);
    state.cursor = page.cursor ?? null;
    state.tabStatus = "ready";
    state.status = "ready";

    const articles = await articlesPromise;
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      state.actor !== actor
    ) {
      return;
    }
    state.standardSite = Array.isArray(articles) ? articles : [];
  } catch (error) {
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      state.actor !== actor
    ) {
      return;
    }
    state.error = toAppError(error, "profile");
    state.tabError = state.error;
    state.tabStatus = "error";
    state.status = "error";
  }
}

function uniquePosts(posts: WirePost[]): TimelinePost[] {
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

function profileTabFeed(actor: string, tab: Exclude<ProfileTab, "posts">): TimelineFeed {
  return { kind: tab, actor };
}

function invokeProfilePage(
  actor: string,
  tab: ProfileTab,
  cursor: string | null,
): Promise<WireTimelinePage> {
  if (tab === "posts") {
    return invoke<WireTimelinePage>("get_author_feed", { actor, cursor });
  }
  return invoke<WireTimelinePage>("get_timeline", {
    feed: profileTabFeed(actor, tab),
    cursor,
  });
}

async function loadProfileTabInto(
  state: ProfileState,
  tab: ProfileTab,
  force = false,
): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const actor = state.actor;
  if (!actor || state.status !== "ready") return;
  if (!force && state.tab === tab && state.tabStatus !== "error") return;
  if (state.tab === tab && state.tabStatus === "loading") return;

  const selection = auth.selection;
  state.tab = tab;
  state.tabStatus = "loading";
  state.tabError = null;
  state.posts = [];
  state.cursor = null;
  state.loadingMore = false;
  state.loadMoreError = null;

  try {
    const page = await invokeProfilePage(actor, tab, null);
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      state.actor !== actor ||
      state.tab !== tab
    ) {
      return;
    }
    state.posts = uniquePosts(page.posts);
    state.cursor = page.cursor ?? null;
    state.tabStatus = "ready";
  } catch (error) {
    if (
      auth.status === "ready" &&
      auth.selection === selection &&
      state.actor === actor &&
      state.tab === tab
    ) {
      state.tabError = toAppError(error, "profile");
      state.tabStatus = "error";
    }
  }
}

async function fetchMoreProfileInto(state: ProfileState): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const actor = state.actor;
  if (
    !actor ||
    state.status !== "ready" ||
    state.tabStatus !== "ready" ||
    state.loadingMore ||
    !state.cursor
  ) {
    return;
  }

  const selection = auth.selection;
  const tab = state.tab;
  state.loadingMore = true;
  state.loadMoreError = null;

  try {
    const page = await invokeProfilePage(actor, tab, state.cursor);
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      state.actor !== actor ||
      state.tab !== tab
    ) {
      return;
    }
    const existing = new Set(state.posts.map((post) => post.id));
    const next = uniquePosts(page.posts).filter(
      (post) => !existing.has(post.id),
    );
    state.posts = [...state.posts, ...next];
    state.cursor = page.cursor ?? null;
  } catch (error) {
    if (
      auth.status === "ready" &&
      auth.selection === selection &&
      state.tab === tab
    ) {
      state.loadMoreError = toAppError(error, "profile");
    }
  } finally {
    if (state.tab === tab) state.loadingMore = false;
  }
}

async function toggleProfileFollow(state: ProfileState): Promise<void> {
  const profile = state.profile;
  if (
    !profile ||
    state.pendingFollow ||
    !isTauriRuntime() ||
    auth.status !== "ready"
  ) {
    return;
  }

  const selection = auth.selection;
  const wasFollowing = Boolean(profile.following);
  state.pendingFollow = true;
  state.followError = null;
  try {
    if (wasFollowing && profile.following) {
      await invoke("unfollow_actor", { uri: profile.following });
      if (
        auth.status !== "ready" ||
        auth.selection !== selection ||
        state.profile?.did !== profile.did
      ) {
        return;
      }
      state.profile = {
        ...profile,
        following: null,
        followers: Math.max(0, profile.followers - 1),
      };
    } else {
      const uri = await invoke<string>("follow_actor", { did: profile.did });
      if (
        auth.status !== "ready" ||
        auth.selection !== selection ||
        state.profile?.did !== profile.did
      ) {
        return;
      }
      state.profile = {
        ...profile,
        following: uri,
        followers: profile.followers + 1,
      };
    }
  } catch (error) {
    if (
      auth.status === "ready" &&
      auth.selection === selection &&
      state.profile?.did === profile.did
    ) {
      state.followError = toAppError(error, "follow");
    }
  } finally {
    if (auth.selection === selection) state.pendingFollow = false;
  }
}

export function loadProfile(actor: string, force = false): Promise<void> {
  return fetchProfileInto(profileState, actor, force);
}

export function loadProfileColumn(
  columnId: string,
  actor: string,
  force = false,
): Promise<void> {
  return fetchProfileInto(profileColumnState(columnId), actor, force);
}

export function loadMoreProfile(): Promise<void> {
  return fetchMoreProfileInto(profileState);
}

export function setProfileTab(tab: ProfileTab): Promise<void> {
  return loadProfileTabInto(profileState, tab);
}

export function retryProfileTab(): Promise<void> {
  return loadProfileTabInto(profileState, profileState.tab, true);
}

export function setProfileColumnTab(
  columnId: string,
  tab: ProfileTab,
): Promise<void> {
  return loadProfileTabInto(profileColumnState(columnId), tab);
}

export function retryProfileColumnTab(columnId: string): Promise<void> {
  const state = profileColumnState(columnId);
  return loadProfileTabInto(state, state.tab, true);
}

export function loadMoreProfileColumn(columnId: string): Promise<void> {
  return fetchMoreProfileInto(profileColumnState(columnId));
}

export function toggleFollow(): Promise<void> {
  return toggleProfileFollow(profileState);
}

export function toggleFollowColumn(columnId: string): Promise<void> {
  return toggleProfileFollow(profileColumnState(columnId));
}

function removeFromProfileState(state: ProfileState, uri: string): void {
  if (state.posts.some((post) => post.id === uri)) {
    state.posts = state.posts.filter((post) => post.id !== uri);
  }
}

/** Remove all loaded posts by an actor after blocking them. */
export function removeActorFromProfile(did: string): void {
  const states = [profileState, ...Object.values(columnStates)];
  for (const state of states) {
    if (state.posts.some((post) => post.author.did === did)) {
      state.posts = state.posts.filter((post) => post.author.did !== did);
    }
  }
}

/** Remove a deleted post from loaded profile views. */
export function removePostFromProfile(uri: string): void {
  removeFromProfileState(profileState, uri);
  for (const state of Object.values(columnStates)) {
    removeFromProfileState(state, uri);
  }
}

export function clearProfile(): void {
  resetProfileState(profileState);
  for (const key of Object.keys(columnStates)) delete columnStates[key];
}
