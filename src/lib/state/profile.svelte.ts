import {
  followActor,
  getAuthorFeed,
  getProfile,
  listStandardSiteArticles,
  setActivitySubscription as requestActivitySubscription,
  unfollowActor,
} from "$lib/api/profile";
import {
  getActorFeeds,
  getActorStarterPacks,
  listActorLists,
} from "$lib/api/discovery";
import { getTimelinePage } from "$lib/api/timeline";
import { searchPosts } from "$lib/api/search";
import { toAppError } from "$lib/domain/errors";
import type { TimelinePost } from "$lib/domain/post";
import type { WireTimelinePage } from "$lib/domain/feedWire";
import {
  emptyProfileState,
  isProfileExtrasTab,
  profileTabFeed,
  resetProfileState,
  uniquePosts,
  type ProfilePostTab,
  type ProfileState,
  type ProfileTab,
} from "$lib/domain/profileModel";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { registerColumnState } from "$lib/state/columnRegistry";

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

registerColumnState("profile", {
  create: createProfileColumnState,
  remove: removeProfileColumnState,
});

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
  state.feeds = [];
  state.lists = [];
  state.starterPacks = [];
  state.tab = "posts";
  state.tabStatus = "loading";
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

  try {
    const articlesPromise = listStandardSiteArticles(actor).catch(() => []);
    const [profile, page] = await Promise.all([
      getProfile(actor),
      getAuthorFeed(actor, null),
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

function invokeProfilePage(
  actor: string,
  tab: ProfilePostTab,
  cursor: string | null,
): Promise<WireTimelinePage> {
  if (tab === "posts") {
    return getAuthorFeed(actor, cursor);
  }
  if (tab === "videos") {
    return getAuthorFeed(actor, cursor, "posts_with_video_only");
  }
  return getTimelinePage(profileTabFeed(actor, tab), cursor);
}

async function loadProfileExtrasInto(
  state: ProfileState,
  tab: "feeds" | "lists" | "starterPacks",
  actor: string,
  selection: number,
): Promise<void> {
  state.tab = tab;
  state.tabStatus = "loading";
  state.tabError = null;
  state.posts = [];
  state.feeds = [];
  state.lists = [];
  state.starterPacks = [];
  state.cursor = null;
  state.loadingMore = false;
  state.loadMoreError = null;
  try {
    if (tab === "feeds") {
      const feeds = await getActorFeeds(actor);
      if (
        auth.status !== "ready" ||
        auth.selection !== selection ||
        state.actor !== actor ||
        state.tab !== tab
      ) {
        return;
      }
      state.feeds = feeds;
    } else if (tab === "lists") {
      const lists = await listActorLists(actor);
      if (
        auth.status !== "ready" ||
        auth.selection !== selection ||
        state.actor !== actor ||
        state.tab !== tab
      ) {
        return;
      }
      state.lists = lists;
    } else {
      const starterPacks = await getActorStarterPacks(actor);
      if (
        auth.status !== "ready" ||
        auth.selection !== selection ||
        state.actor !== actor ||
        state.tab !== tab
      ) {
        return;
      }
      state.starterPacks = starterPacks;
    }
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
  if (isProfileExtrasTab(tab)) {
    await loadProfileExtrasInto(state, tab, actor, selection);
    return;
  }
  state.tab = tab;
  state.tabStatus = "loading";
  state.tabError = null;
  state.posts = [];
  state.feeds = [];
  state.lists = [];
  state.starterPacks = [];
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
  if (isProfileExtrasTab(tab)) return;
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

async function searchProfileInto(
  state: ProfileState,
  query?: string,
): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const actor = state.actor;
  if (!actor || state.status !== "ready") return;
  const raw = query ?? state.searchQuery;
  const q = raw.trim();
  state.searchQuery = raw;
  state.searchSubmitted = q;
  state.searchPosts = [];
  state.searchCursor = null;
  state.searchLoadingMore = false;
  state.searchError = null;
  state.searchLoadMoreError = null;
  if (!q) {
    state.searchStatus = "idle";
    return;
  }
  const selection = auth.selection;
  state.searchStatus = "loading";
  try {
    const page = await searchPosts(q, null, { author: actor });
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      state.actor !== actor ||
      state.searchSubmitted !== q
    ) {
      return;
    }
    state.searchPosts = uniquePosts(page.posts);
    state.searchCursor = page.cursor ?? null;
    state.searchStatus = "ready";
  } catch (error) {
    if (
      auth.status === "ready" &&
      auth.selection === selection &&
      state.actor === actor &&
      state.searchSubmitted === q
    ) {
      state.searchError = toAppError(error, "search");
      state.searchStatus = "error";
    }
  }
}

async function loadMoreProfileSearchInto(state: ProfileState): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const actor = state.actor;
  const q = state.searchSubmitted;
  const cursor = state.searchCursor;
  if (
    !actor ||
    !q ||
    !cursor ||
    state.searchStatus !== "ready" ||
    state.searchLoadingMore
  ) {
    return;
  }
  const selection = auth.selection;
  state.searchLoadingMore = true;
  state.searchLoadMoreError = null;
  try {
    const page = await searchPosts(q, cursor, { author: actor });
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      state.actor !== actor ||
      state.searchSubmitted !== q
    ) {
      return;
    }
    const existing = new Set(state.searchPosts.map((post) => post.id));
    const next = uniquePosts(page.posts).filter(
      (post) => !existing.has(post.id),
    );
    state.searchPosts = [...state.searchPosts, ...next];
    state.searchCursor = page.cursor ?? null;
  } catch (error) {
    if (
      auth.status === "ready" &&
      auth.selection === selection &&
      state.actor === actor &&
      state.searchSubmitted === q
    ) {
      state.searchLoadMoreError = toAppError(error, "search");
    }
  } finally {
    if (state.searchSubmitted === q) state.searchLoadingMore = false;
  }
}

function clearProfileSearchState(state: ProfileState): void {
  state.searchQuery = "";
  state.searchSubmitted = "";
  state.searchStatus = "idle";
  state.searchPosts = [];
  state.searchCursor = null;
  state.searchLoadingMore = false;
  state.searchError = null;
  state.searchLoadMoreError = null;
}

async function updateActivitySubscriptionInto(
  state: ProfileState,
  post: boolean,
  reply: boolean,
): Promise<boolean> {
  const profile = state.profile;
  if (
    !profile ||
    state.activityPending ||
    !isTauriRuntime() ||
    auth.status !== "ready"
  ) {
    return false;
  }
  const selection = auth.selection;
  state.activityPending = true;
  state.activityError = null;
  try {
    const subscription = await requestActivitySubscription(
      profile.did,
      post,
      reply,
    );
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      state.profile?.did !== profile.did
    ) {
      return false;
    }
    state.profile = { ...profile, activitySubscription: subscription };
    return true;
  } catch (error) {
    if (
      auth.status === "ready" &&
      auth.selection === selection &&
      state.profile?.did === profile.did
    ) {
      state.activityError = toAppError(error, "profile");
    }
    return false;
  } finally {
    if (auth.selection === selection) state.activityPending = false;
  }
}

export function updateActivitySubscription(
  post: boolean,
  reply: boolean,
): Promise<boolean> {
  return updateActivitySubscriptionInto(profileState, post, reply);
}

export function updateActivitySubscriptionColumn(
  columnId: string,
  post: boolean,
  reply: boolean,
): Promise<boolean> {
  return updateActivitySubscriptionInto(profileColumnState(columnId), post, reply);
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
      await unfollowActor(profile.following);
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
      const uri = await followActor(profile.did);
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

export function runProfileSearch(query?: string): Promise<void> {
  return searchProfileInto(profileState, query);
}

export function runProfileColumnSearch(
  columnId: string,
  query?: string,
): Promise<void> {
  return searchProfileInto(profileColumnState(columnId), query);
}

export function loadMoreProfileSearch(): Promise<void> {
  return loadMoreProfileSearchInto(profileState);
}

export function loadMoreProfileColumnSearch(columnId: string): Promise<void> {
  return loadMoreProfileSearchInto(profileColumnState(columnId));
}

export function clearProfileSearch(): void {
  clearProfileSearchState(profileState);
}

export function clearProfileColumnSearch(columnId: string): void {
  clearProfileSearchState(profileColumnState(columnId));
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

function updatePostInProfileState(
  state: ProfileState,
  uri: string,
  patch: Partial<TimelinePost>,
): void {
  const apply = (posts: TimelinePost[]) =>
    posts.map((post) => (post.id === uri ? { ...post, ...patch } : post));
  if (state.posts.some((post) => post.id === uri)) {
    state.posts = apply(state.posts);
  }
  if (state.searchPosts.some((post) => post.id === uri)) {
    state.searchPosts = apply(state.searchPosts);
  }
}

/** Patch a post across loaded profile views and profile search results. */
export function updatePostInProfiles(
  uri: string,
  patch: Partial<TimelinePost>,
): void {
  updatePostInProfileState(profileState, uri, patch);
  for (const state of Object.values(columnStates)) {
    updatePostInProfileState(state, uri, patch);
  }
}

function removeFromProfileState(state: ProfileState, uri: string): void {
  if (state.posts.some((post) => post.id === uri)) {
    state.posts = state.posts.filter((post) => post.id !== uri);
  }
  if (state.searchPosts.some((post) => post.id === uri)) {
    state.searchPosts = state.searchPosts.filter((post) => post.id !== uri);
  }
}

/** Remove all loaded posts by an actor after blocking them. */
export function removeActorFromProfile(did: string): void {
  const states = [profileState, ...Object.values(columnStates)];
  for (const state of states) {
    if (state.posts.some((post) => post.author.did === did)) {
      state.posts = state.posts.filter((post) => post.author.did !== did);
    }
    if (state.searchPosts.some((post) => post.author.did === did)) {
      state.searchPosts = state.searchPosts.filter(
        (post) => post.author.did !== did,
      );
    }
  }
}

/** Remove a deleted starter pack from loaded profile views. */
export function removeStarterPackFromProfile(uri: string): void {
  for (const state of [profileState, ...Object.values(columnStates)]) {
    if (state.starterPacks.some((pack) => pack.uri === uri)) {
      state.starterPacks = state.starterPacks.filter((pack) => pack.uri !== uri);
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
