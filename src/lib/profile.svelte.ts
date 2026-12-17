import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/auth.svelte";
import { toAppError, type AppError } from "$lib/errors";
import { mapWirePost, type WireTimelinePage } from "$lib/feedWire";
import type { TimelinePost } from "$lib/post";

export interface ProfileSummary {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  banner?: string | null;
  description?: string | null;
  following?: string | null;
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

export const profileState = $state<{
  actor: string | null;
  status: ProfileStatus;
  profile: ProfileSummary | null;
  standardSite: StandardSiteArticle[];
  posts: TimelinePost[];
  cursor: string | null;
  loadingMore: boolean;
  error: AppError | null;
  loadMoreError: AppError | null;
  pendingFollow: boolean;
  followError: AppError | null;
}>({
  actor: null,
  status: "idle",
  profile: null,
  standardSite: [],
  posts: [],
  cursor: null,
  loadingMore: false,
  error: null,
  loadMoreError: null,
  pendingFollow: false,
  followError: null,
});

export async function loadProfile(actor: string, force = false): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (!force && profileState.actor === actor && profileState.status === "ready") {
    return;
  }
  if (profileState.actor === actor && profileState.status === "loading") return;

  const selection = auth.selection;
  profileState.actor = actor;
  profileState.status = "loading";
  profileState.profile = null;
  profileState.standardSite = [];
  profileState.posts = [];
  profileState.cursor = null;
  profileState.loadingMore = false;
  profileState.error = null;
  profileState.loadMoreError = null;
  profileState.pendingFollow = false;
  profileState.followError = null;

  try {
    const articlesPromise = invoke<StandardSiteArticle[]>(
      "list_standard_site_articles",
      { actor },
    ).catch(() => []);
    const [profile, page, articles] = await Promise.all([
      invoke<ProfileSummary>("get_profile", { actor }),
      invoke<WireTimelinePage>("get_author_feed", { actor, cursor: null }),
      articlesPromise,
    ]);
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      profileState.actor !== actor
    ) {
      return;
    }
    profileState.profile = profile;
    profileState.standardSite = Array.isArray(articles) ? articles : [];
    profileState.posts = page.posts.map(mapWirePost);
    profileState.cursor = page.cursor ?? null;
    profileState.status = "ready";
  } catch (error) {
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      profileState.actor !== actor
    ) {
      return;
    }
    profileState.error = toAppError(error, "profile");
    profileState.status = "error";
  }
}

export async function loadMoreProfile(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const actor = profileState.actor;
  if (
    !actor ||
    profileState.status !== "ready" ||
    profileState.loadingMore ||
    !profileState.cursor
  ) {
    return;
  }

  const selection = auth.selection;
  profileState.loadingMore = true;
  profileState.loadMoreError = null;

  try {
    const page = await invoke<WireTimelinePage>("get_author_feed", {
      actor,
      cursor: profileState.cursor,
    });
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      profileState.actor !== actor
    ) {
      return;
    }
    const existing = new Set(profileState.posts.map((post) => post.id));
    const next = page.posts
      .map(mapWirePost)
      .filter((post) => !existing.has(post.id));
    profileState.posts = [...profileState.posts, ...next];
    profileState.cursor = page.cursor ?? null;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      profileState.loadMoreError = toAppError(error, "profile");
    }
  } finally {
    profileState.loadingMore = false;
  }
}

export async function toggleFollow(): Promise<void> {
  const profile = profileState.profile;
  if (
    !profile ||
    profileState.pendingFollow ||
    !isTauriRuntime() ||
    auth.status !== "ready"
  ) {
    return;
  }

  const selection = auth.selection;
  const wasFollowing = Boolean(profile.following);
  profileState.pendingFollow = true;
  profileState.followError = null;
  try {
    if (wasFollowing && profile.following) {
      await invoke("unfollow_actor", { uri: profile.following });
      if (
        auth.status !== "ready" ||
        auth.selection !== selection ||
        profileState.profile?.did !== profile.did
      ) {
        return;
      }
      profileState.profile = {
        ...profile,
        following: null,
        followers: Math.max(0, profile.followers - 1),
      };
    } else {
      const uri = await invoke<string>("follow_actor", { did: profile.did });
      if (
        auth.status !== "ready" ||
        auth.selection !== selection ||
        profileState.profile?.did !== profile.did
      ) {
        return;
      }
      profileState.profile = {
        ...profile,
        following: uri,
        followers: profile.followers + 1,
      };
    }
  } catch (error) {
    if (
      auth.status === "ready" &&
      auth.selection === selection &&
      profileState.profile?.did === profile.did
    ) {
      profileState.followError = toAppError(error, "follow");
    }
  } finally {
    if (auth.selection === selection) profileState.pendingFollow = false;
  }
}

export function clearProfile(): void {
  profileState.actor = null;
  profileState.status = "idle";
  profileState.profile = null;
  profileState.standardSite = [];
  profileState.posts = [];
  profileState.cursor = null;
  profileState.loadingMore = false;
  profileState.error = null;
  profileState.loadMoreError = null;
  profileState.pendingFollow = false;
  profileState.followError = null;
}
