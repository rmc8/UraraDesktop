import { invoke } from "@tauri-apps/api/core";
import type {
  AccountEmailInfo,
  AppNotificationPrefs,
  AppPasswordSummary,
  ChatNotificationPrefName,
  ChatNotificationPrefs,
  ChatSettings,
  ContentSettings,
  CreatedAppPassword,
  DisplaySettings,
  InterestsSettings,
  MutedWord,
  NotificationPrefName,
  PostInteractionSettings,
  VerificationSettings,
} from "$lib/domain/settingsModel";
import type { ReplyRestriction } from "$lib/domain/composeModel";

export function getChatSettings(): Promise<ChatSettings> {
  return invoke<ChatSettings>("get_chat_settings");
}

export function setChatSettings(
  allowIncoming: ChatSettings["allowIncoming"],
  allowGroupInvites: ChatSettings["allowGroupInvites"],
): Promise<ChatSettings> {
  return invoke<ChatSettings>("set_chat_settings", {
    allowIncoming,
    allowGroupInvites,
  });
}

export function getChatNotificationPrefs(): Promise<ChatNotificationPrefs> {
  return invoke<ChatNotificationPrefs>("get_chat_notification_prefs");
}

export function updateChatNotificationPref(input: {
  name: ChatNotificationPrefName;
  include: "all" | "follows";
  push: boolean;
}): Promise<ChatNotificationPrefs> {
  return invoke<ChatNotificationPrefs>("update_chat_notification_pref", {
    input,
  });
}

export function getNotificationPrefs(): Promise<AppNotificationPrefs> {
  return invoke<AppNotificationPrefs>("get_notification_prefs");
}

export function updateNotificationPref(input: {
  name: NotificationPrefName;
  include?: "all" | "follows";
  list: boolean;
  push: boolean;
}): Promise<AppNotificationPrefs> {
  return invoke<AppNotificationPrefs>("update_notification_pref", { input });
}

export function getMutedWords(): Promise<MutedWord[]> {
  return invoke<MutedWord[]>("get_muted_words");
}

export function addMutedWord(value: string): Promise<MutedWord[]> {
  return invoke<MutedWord[]>("add_muted_word", { value });
}

export function removeMutedWord(idOrValue: string): Promise<MutedWord[]> {
  return invoke<MutedWord[]>("remove_muted_word", { idOrValue });
}

export function getPostInteractionPrefs(): Promise<PostInteractionSettings> {
  return invoke<PostInteractionSettings>("get_post_interaction_prefs");
}

export function updatePostInteractionPrefs(
  replyRestriction: ReplyRestriction,
): Promise<PostInteractionSettings> {
  return invoke<PostInteractionSettings>("update_post_interaction_prefs", {
    replyRestriction,
  });
}

export function getHiddenPosts(): Promise<string[]> {
  return invoke<string[]>("get_hidden_posts");
}

export function hidePost(uri: string): Promise<string[]> {
  return invoke<string[]>("hide_post", { uri });
}

export function unhidePost(uri: string): Promise<string[]> {
  return invoke<string[]>("unhide_post", { uri });
}

export function getDisplaySettings(): Promise<DisplaySettings> {
  return invoke<DisplaySettings>("get_display_settings");
}

export function updateFeedViewPrefs(input: {
  hideReplies: boolean;
  hideRepliesByUnfollowed: boolean;
  hideReposts: boolean;
  hideQuotePosts: boolean;
}): Promise<DisplaySettings> {
  return invoke<DisplaySettings>("update_feed_view_prefs", input);
}

export function updateThreadViewPrefs(sort: string): Promise<DisplaySettings> {
  return invoke<DisplaySettings>("update_thread_view_prefs", { sort });
}

export function getContentSettings(): Promise<ContentSettings> {
  return invoke<ContentSettings>("get_content_settings");
}

export function getInterestsSettings(): Promise<InterestsSettings> {
  return invoke<InterestsSettings>("get_interests_settings");
}

export function updateInterestsSettings(
  tags: string[],
): Promise<InterestsSettings> {
  return invoke<InterestsSettings>("update_interests_settings", { tags });
}

export function getVerificationSettings(): Promise<VerificationSettings> {
  return invoke<VerificationSettings>("get_verification_settings");
}

export function updateVerificationSettings(
  hideBadges: boolean,
): Promise<VerificationSettings> {
  return invoke<VerificationSettings>("update_verification_settings", {
    hideBadges,
  });
}

export function updateAdultContentPref(
  enabled: boolean,
): Promise<ContentSettings> {
  return invoke<ContentSettings>("update_adult_content_pref", { enabled });
}

export function updateContentLabelPref(
  label: string,
  visibility: string,
): Promise<ContentSettings> {
  return invoke<ContentSettings>("update_content_label_pref", {
    label,
    visibility,
  });
}

export function listAppPasswords(): Promise<AppPasswordSummary[]> {
  return invoke<AppPasswordSummary[]>("list_app_passwords");
}

export function createAppPassword(name: string): Promise<CreatedAppPassword> {
  return invoke<CreatedAppPassword>("create_app_password", { name });
}

export function getAccountEmailInfo(): Promise<AccountEmailInfo> {
  return invoke<AccountEmailInfo>("get_account_email_info");
}

export function updateEmailAuthFactor(
  email: string,
  enabled: boolean,
): Promise<AccountEmailInfo> {
  return invoke<AccountEmailInfo>("update_email_auth_factor", {
    email,
    enabled,
  });
}

export function exportRepoCar(): Promise<string> {
  return invoke<string>("export_repo_car");
}

export function revokeAppPassword(
  name: string,
): Promise<AppPasswordSummary[]> {
  return invoke<AppPasswordSummary[]>("revoke_app_password", { name });
}
