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

export type NotificationPrefName =
  | "like"
  | "reply"
  | "repost"
  | "mention"
  | "quote"
  | "follow";

export const NOTIFICATION_PREF_NAMES: NotificationPrefName[] = [
  "like",
  "reply",
  "repost",
  "mention",
  "quote",
  "follow",
];

export interface FilterableNotificationPref {
  include: "all" | "follows";
  list: boolean;
  push: boolean;
}

export type AppNotificationPrefs = Record<
  NotificationPrefName,
  FilterableNotificationPref
>;

export interface MutedWord {
  id: string;
  value: string;
  targets: string[];
  actorTarget?: string | null;
}

export interface FeedViewSettings {
  hideReplies: boolean;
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
