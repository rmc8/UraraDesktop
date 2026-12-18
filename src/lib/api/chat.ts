import { invoke } from "@tauri-apps/api/core";
import type {
  ChatMessage,
  ChatUnreadCounts,
  ConvoPage,
  ConvoSummary,
  MessagePage,
} from "$lib/domain/chatModel";

export function listConvos(cursor: string | null): Promise<ConvoPage> {
  return invoke<ConvoPage>("list_convos", { cursor });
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
