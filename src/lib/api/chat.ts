import { invoke } from "@tauri-apps/api/core";
import type {
  ChatMemberPage,
  ChatMessage,
  ChatUnreadCounts,
  ConvoPage,
  ConvoSummary,
  MessagePage,
} from "$lib/domain/chatModel";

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
): Promise<ChatMessage> {
  return invoke<ChatMessage>("send_message", { convo, text });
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

export function setConvoMuted(
  convo: string,
  muted: boolean,
): Promise<ConvoSummary> {
  return invoke<ConvoSummary>("set_convo_muted", { convo, muted });
}
