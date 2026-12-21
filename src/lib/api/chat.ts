import { invoke } from "@tauri-apps/api/core";
import type {
  ChatJoinLink,
  ChatJoinRequestPage,
  ChatMemberPage,
  ChatMessage,
  ChatUnreadCounts,
  ConvoPage,
  ConvoSummary,
  GroupJoinResult,
  MessagePage,
} from "$lib/domain/chatModel";

export interface ChatLogPage {
  cursor?: string | null;
  logs: unknown[];
}

export function getChatLog(cursor: string | null): Promise<ChatLogPage> {
  return invoke<ChatLogPage>("get_chat_log", { cursor });
}

export function listConvos(cursor: string | null): Promise<ConvoPage> {
  return invoke<ConvoPage>("list_convos", { cursor });
}

export function listConvoRequests(cursor: string | null): Promise<ConvoPage> {
  return invoke<ConvoPage>("list_convo_requests", { cursor });
}

export function acceptConvo(convo: string): Promise<void> {
  return invoke("accept_convo", { convo });
}

export function getMessages(
  convo: string,
  cursor: string | null,
): Promise<MessagePage> {
  return invoke<MessagePage>("get_messages", { convo, cursor });
}

export function markConvoRead(
  convo: string,
  message: string | null,
): Promise<ConvoSummary> {
  return invoke<ConvoSummary>("mark_convo_read", { convo, message });
}

export function sendMessage(
  convo: string,
  text: string,
  replyTo: string | null = null,
): Promise<ChatMessage> {
  if (replyTo) {
    return invoke<ChatMessage>("send_message", { convo, text, replyTo });
  }
  return invoke<ChatMessage>("send_message", { convo, text });
}

export function deleteMessageForSelf(
  convo: string,
  message: string,
): Promise<void> {
  return invoke("delete_message_for_self", { convo, message });
}

export function startConvo(member: string): Promise<ConvoSummary> {
  return invoke<ConvoSummary>("start_convo", { member });
}

export function getChatUnreadCounts(): Promise<ChatUnreadCounts> {
  return invoke<ChatUnreadCounts>("get_chat_unread_counts");
}

export function addMessageReaction(
  convo: string,
  message: string,
  value: string,
): Promise<ChatMessage> {
  return invoke<ChatMessage>("add_message_reaction", { convo, message, value });
}

export function removeMessageReaction(
  convo: string,
  message: string,
  value: string,
): Promise<ChatMessage> {
  return invoke<ChatMessage>("remove_message_reaction", {
    convo,
    message,
    value,
  });
}

export function createGroupChat(
  name: string,
  members: string[],
): Promise<ConvoSummary> {
  return invoke<ConvoSummary>("create_group_chat", { name, members });
}

export function getConvoMembers(
  convo: string,
  cursor: string | null,
): Promise<ChatMemberPage> {
  return invoke<ChatMemberPage>("get_convo_members", { convo, cursor });
}

export function addGroupMembers(
  convo: string,
  members: string[],
): Promise<ConvoSummary> {
  return invoke<ConvoSummary>("add_group_members", { convo, members });
}

export function removeGroupMember(
  convo: string,
  member: string,
): Promise<ConvoSummary> {
  return invoke<ConvoSummary>("remove_group_member", { convo, member });
}

export function editGroupName(
  convo: string,
  name: string,
): Promise<ConvoSummary> {
  return invoke<ConvoSummary>("edit_group_name", { convo, name });
}

export function leaveConvo(convo: string): Promise<void> {
  return invoke("leave_convo", { convo });
}

export function setGroupLocked(
  convo: string,
  locked: boolean,
): Promise<ConvoSummary> {
  return invoke<ConvoSummary>("set_group_locked", { convo, locked });
}

export function setConvoMuted(
  convo: string,
  muted: boolean,
): Promise<ConvoSummary> {
  return invoke<ConvoSummary>("set_convo_muted", { convo, muted });
}

export function createGroupJoinLink(
  convo: string,
  joinRule: string,
  requireApproval: boolean,
): Promise<ChatJoinLink> {
  return invoke<ChatJoinLink>("create_group_join_link", {
    convo,
    joinRule,
    requireApproval,
  });
}

export function editGroupJoinLink(
  convo: string,
  joinRule: string,
  requireApproval: boolean,
): Promise<ChatJoinLink> {
  return invoke<ChatJoinLink>("edit_group_join_link", {
    convo,
    joinRule,
    requireApproval,
  });
}

export function enableGroupJoinLink(convo: string): Promise<ChatJoinLink> {
  return invoke<ChatJoinLink>("enable_group_join_link", { convo });
}

export function disableGroupJoinLink(convo: string): Promise<ChatJoinLink> {
  return invoke<ChatJoinLink>("disable_group_join_link", { convo });
}

export function listJoinRequests(
  convo: string,
  cursor: string | null,
): Promise<ChatJoinRequestPage> {
  return invoke<ChatJoinRequestPage>("list_join_requests", { convo, cursor });
}

export function approveJoinRequest(
  convo: string,
  member: string,
): Promise<ConvoSummary> {
  return invoke<ConvoSummary>("approve_join_request", { convo, member });
}

export function rejectJoinRequest(
  convo: string,
  member: string,
): Promise<void> {
  return invoke("reject_join_request", { convo, member });
}

export function markJoinRequestsRead(convo: string): Promise<void> {
  return invoke("mark_join_requests_read", { convo });
}

export function joinGroup(link: string): Promise<GroupJoinResult> {
  return invoke<GroupJoinResult>("join_group", { link });
}

export function withdrawJoinRequest(convo: string): Promise<void> {
  return invoke("withdraw_join_request", { convo });
}
