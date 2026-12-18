import { invoke } from "@tauri-apps/api/core";
import type { WireTimelinePage } from "$lib/domain/feedWire";
import type { WireActorPage } from "$lib/domain/actorModel";
import type {
  ActivitySubscriptionSummary,
  ProfileSummary,
  StandardSiteArticle,
} from "$lib/domain/profileModel";

export function getProfile(actor: string): Promise<ProfileSummary> {
  return invoke<ProfileSummary>("get_profile", { actor });
}

export function getAuthorFeed(
  actor: string,
  cursor: string | null,
  filter?: string,
): Promise<WireTimelinePage> {
  if (filter) {
    return invoke<WireTimelinePage>("get_author_feed", {
      actor,
      cursor,
      filter,
    });
  }
  return invoke<WireTimelinePage>("get_author_feed", { actor, cursor });
}

export function listStandardSiteArticles(
  actor: string,
): Promise<StandardSiteArticle[]> {
  return invoke<StandardSiteArticle[]>("list_standard_site_articles", {
    actor,
  });
}

export function followActor(did: string): Promise<string> {
  return invoke<string>("follow_actor", { did });
}

export function unfollowActor(uri: string): Promise<void> {
  return invoke("unfollow_actor", { uri });
}

export interface ProfileImageUpload {
  data: string;
  mimeType: string;
}

export interface UpdateProfileInput {
  displayName: string;
  description: string;
  pronouns: string;
  avatar: ProfileImageUpload | null;
  banner: ProfileImageUpload | null;
  removeAvatar: boolean;
  removeBanner: boolean;
}

export function updateProfile(input: UpdateProfileInput): Promise<void> {
  return invoke("update_profile", { input });
}

export function setPinnedPost(uri: string | null): Promise<string | null> {
  return invoke<string | null>("set_pinned_post", { uri });
}

export function setActivitySubscription(
  actor: string,
  post: boolean,
  reply: boolean,
): Promise<ActivitySubscriptionSummary> {
  return invoke<ActivitySubscriptionSummary>("set_activity_subscription", {
    actor,
    post,
    reply,
  });
}

export function getActivitySubscriptions(
  cursor: string | null,
): Promise<WireActorPage> {
  return invoke<WireActorPage>("get_activity_subscriptions", { cursor });
}

export interface ProfileLinkInput {
  uri?: string | null;
  cid?: string | null;
  url: string;
  title?: string;
}

export function updateProfileLinks(links: ProfileLinkInput[]): Promise<void> {
  return invoke("update_profile_links", { links });
}
