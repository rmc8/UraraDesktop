import type { ReplyRestriction } from "$lib/domain/composeModel";

export type AllowIncoming = "all" | "following" | "none";

export interface PostInteractionSettings {
  replyRestriction: ReplyRestriction;
}

export interface ChatSettings {
  allowIncoming: AllowIncoming;
  allowGroupInvites: AllowIncoming;
}

export interface ChatNotificationPreference {
  include: "all" | "follows";
  push: boolean;
}

export interface ChatNotificationPrefs {
  chat: ChatNotificationPreference;
  chatRequest: ChatNotificationPreference;
}

export type ChatNotificationPrefName = "chat" | "chatRequest";

export type FilterableNotificationPrefName =
  | "like"
  | "likeViaRepost"
  | "reply"
  | "repost"
  | "repostViaRepost"
  | "mention"
  | "quote"
  | "follow";

export type BasicNotificationPrefName =
  | "starterpackJoined"
  | "subscribedPost"
  | "unverified"
  | "verified";

export type NotificationPrefName =
  | FilterableNotificationPrefName
  | BasicNotificationPrefName;

export const FILTERABLE_NOTIFICATION_PREF_NAMES: FilterableNotificationPrefName[] =
  [
    "like",
    "likeViaRepost",
    "reply",
    "repost",
    "repostViaRepost",
    "mention",
    "quote",
    "follow",
  ];

export const BASIC_NOTIFICATION_PREF_NAMES: BasicNotificationPrefName[] = [
  "starterpackJoined",
  "subscribedPost",
  "verified",
  "unverified",
];

export const NOTIFICATION_PREF_NAMES: NotificationPrefName[] = [
  ...FILTERABLE_NOTIFICATION_PREF_NAMES,
  ...BASIC_NOTIFICATION_PREF_NAMES,
];

export interface FilterableNotificationPref {
  include: "all" | "follows";
  list: boolean;
  push: boolean;
}

export interface BasicNotificationPref {
  list: boolean;
  push: boolean;
}

export type AppNotificationPrefs = Record<
  FilterableNotificationPrefName,
  FilterableNotificationPref
> &
  Record<BasicNotificationPrefName, BasicNotificationPref>;

export interface MutedWord {
  id: string;
  value: string;
  targets: string[];
  actorTarget?: string | null;
}

export interface FeedViewSettings {
  hideReplies: boolean;
  hideRepliesByUnfollowed: boolean;
  hideReposts: boolean;
  hideQuotePosts: boolean;
}

export interface ThreadViewSettings {
  sort: string;
}

export interface DisplaySettings {
  feedView: FeedViewSettings;
  threadView: ThreadViewSettings;
}

export interface ContentLabelVisibility {
  label: string;
  visibility: string;
}

export interface ContentSettings {
  adultContentEnabled: boolean;
  labels: ContentLabelVisibility[];
}

export const CONTENT_LABELS = [
  "nudity",
  "sexual",
  "graphic-media",
  "violence",
  "hate",
  "spam",
] as const;

export const CONTENT_VISIBILITIES = ["show", "warn", "hide"] as const;

export const THREAD_SORTS = [
  "hotness",
  "oldest",
  "newest",
  "most-likes",
  "random",
] as const;

export interface AppPasswordSummary {
  name: string;
  createdAt: string;
  privileged: boolean;
}

export const INTEREST_TAGS = [
  "animals",
  "art",
  "books",
  "comedy",
  "comics",
  "culture",
  "dev",
  "education",
  "finance",
  "food",
  "gaming",
  "journalism",
  "movies",
  "music",
  "nature",
  "news",
  "pets",
  "photography",
  "politics",
  "science",
  "sports",
  "tech",
  "tv",
  "writers",
] as const;

export interface InterestsSettings {
  tags: string[];
  updatedAt?: string | null;
}

export interface VerificationSettings {
  hideBadges: boolean;
}

export interface AccountEmailInfo {
  email: string | null;
  emailAuthFactor: boolean;
  emailConfirmed: boolean;
}

export interface CreatedAppPassword {
  name: string;
  password: string;
  createdAt: string;
  privileged: boolean;
}

/** Effective visibility for a label, defaulting to `show` when unset. */
export function labelVisibility(
  settings: ContentSettings | null,
  label: string,
): string {
  return (
    settings?.labels.find((item) => item.label === label)?.visibility ?? "show"
  );
}
