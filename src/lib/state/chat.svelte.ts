import { invoke } from "@tauri-apps/api/core";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";

export interface ChatMember {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
}

export interface ConvoSummary {
  id: string;
  members: ChatMember[];
  lastText?: string | null;
  lastSentAt?: string | null;
  lastSenderDid?: string | null;
  unreadCount: number;
  muted: boolean;
}

export interface ChatMessage {
  id: string;
  senderDid: string;
  text: string;
  sentAt: string;
}

interface ConvoPage {
  convos: ConvoSummary[];
  cursor?: string | null;
}

interface MessagePage {
  messages: ChatMessage[];
  cursor?: string | null;
}

interface ChatUnreadCounts {
  unreadAcceptedConvos: number;
  unreadRequestConvos: number;
}

export type ChatStatus = "idle" | "loading" | "ready" | "error";

export const chatUnread = $state<{ accepted: number; requests: number }>({
  accepted: 0,
  requests: 0,
});

export const chatState = $state<{
  status: ChatStatus;
  convos: ConvoSummary[];
  cursor: string | null;
  error: AppError | null;
  loadingMore: boolean;
  activeConvoId: string | null;
  messagesStatus: ChatStatus;
  messages: ChatMessage[];
  messagesCursor: string | null;
  messagesError: AppError | null;
  messagesLoadMoreError: AppError | null;
  loadingMessagesMore: boolean;
  sending: boolean;
  sendError: AppError | null;
}>({
  status: "idle",
  convos: [],
  cursor: null,
  error: null,
  loadingMore: false,
  activeConvoId: null,
  messagesStatus: "idle",
  messages: [],
  messagesCursor: null,
  messagesError: null,
  messagesLoadMoreError: null,
  loadingMessagesMore: false,
  sending: false,
  sendError: null,
});

function upsertConvo(convo: ConvoSummary): void {
  const index = chatState.convos.findIndex((item) => item.id === convo.id);
  if (index === -1) {
    chatState.convos = [convo, ...chatState.convos];
    return;
  }
  const next = [...chatState.convos];
  next[index] = convo;
  chatState.convos = next;
}

export async function loadConvos(force = false): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (chatState.status === "loading") return;
  if (chatState.status === "ready" && !force) return;

  const selection = auth.selection;
  chatState.status = "loading";
  chatState.error = null;

  try {
    const page = await invoke<ConvoPage>("list_convos", { cursor: null });
    if (auth.status !== "ready" || auth.selection !== selection) return;
    chatState.convos = page.convos;
    chatState.cursor = page.cursor ?? null;
    chatState.status = "ready";
  } catch (error) {
    if (auth.status !== "ready" || auth.selection !== selection) return;
    chatState.error = toAppError(error, "chat");
    chatState.status = "error";
  }
}

export async function loadMoreConvos(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (
    chatState.status !== "ready" ||
    chatState.loadingMore ||
    !chatState.cursor
  ) {
    return;
  }

  const selection = auth.selection;
  chatState.loadingMore = true;

  try {
    const page = await invoke<ConvoPage>("list_convos", {
      cursor: chatState.cursor,
    });
    if (auth.status !== "ready" || auth.selection !== selection) return;
    const existing = new Set(chatState.convos.map((convo) => convo.id));
    const next = page.convos.filter((convo) => !existing.has(convo.id));
    chatState.convos = [...chatState.convos, ...next];
    chatState.cursor = page.cursor ?? null;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.error = toAppError(error, "chat");
    }
  } finally {
    chatState.loadingMore = false;
  }
}

// The API returns newest-first pages; display and append chronologically.
function chronological(messages: ChatMessage[]): ChatMessage[] {
  return [...messages].reverse();
}

export async function loadMessages(
  convoId: string,
  force = false,
): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (
    !force &&
    chatState.activeConvoId === convoId &&
    chatState.messagesStatus === "ready"
  ) {
    return;
  }
  if (
    chatState.activeConvoId === convoId &&
    chatState.messagesStatus === "loading"
  ) {
    return;
  }

  const selection = auth.selection;
  if (chatState.activeConvoId !== convoId) {
    chatState.activeConvoId = convoId;
    chatState.messages = [];
    chatState.messagesCursor = null;
    chatState.sendError = null;
  }
  chatState.messagesStatus = "loading";
  chatState.messagesError = null;
  chatState.messagesLoadMoreError = null;

  try {
    const page = await invoke<MessagePage>("get_messages", {
      convo: convoId,
      cursor: null,
    });
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      chatState.activeConvoId !== convoId
    ) {
      return;
    }
    chatState.messages = chronological(page.messages);
    chatState.messagesCursor = page.cursor ?? null;
    chatState.messagesStatus = "ready";
    const latest = chatState.messages.at(-1);
    void markConvoRead(convoId, latest?.id ?? null);
  } catch (error) {
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      chatState.activeConvoId !== convoId
    ) {
      return;
    }
    chatState.messagesError = toAppError(error, "chat");
    chatState.messagesStatus = "error";
  }
}

export async function loadMoreMessages(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const convoId = chatState.activeConvoId;
  if (
    !convoId ||
    chatState.messagesStatus !== "ready" ||
    chatState.loadingMessagesMore ||
    !chatState.messagesCursor
  ) {
    return;
  }

  const selection = auth.selection;
  chatState.loadingMessagesMore = true;
  chatState.messagesLoadMoreError = null;

  try {
    const page = await invoke<MessagePage>("get_messages", {
      convo: convoId,
      cursor: chatState.messagesCursor,
    });
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      chatState.activeConvoId !== convoId
    ) {
      return;
    }
    const existing = new Set(chatState.messages.map((message) => message.id));
    const older = chronological(page.messages).filter(
      (message) => !existing.has(message.id),
    );
    chatState.messages = [...older, ...chatState.messages];
    chatState.messagesCursor = page.cursor ?? null;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.messagesLoadMoreError = toAppError(error, "chat");
    }
  } finally {
    chatState.loadingMessagesMore = false;
  }
}

export async function markConvoRead(
  convoId: string,
  messageId: string | null,
): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const selection = auth.selection;

  try {
    const updated = await invoke<ConvoSummary>("mark_convo_read", {
      convo: convoId,
      message: messageId,
    });
    if (auth.status !== "ready" || auth.selection !== selection) return;
    if (updated?.id) upsertConvo({ ...updated, unreadCount: 0 });
    void refreshChatUnread();
  } catch {
    // Read receipts are best-effort; the next load retries.
  }
}

export async function sendChatMessage(text: string): Promise<boolean> {
  const convoId = chatState.activeConvoId;
  const trimmed = text.trim();
  if (!convoId || !trimmed || chatState.sending) return false;
  if (!isTauriRuntime() || auth.status !== "ready") return false;

  const selection = auth.selection;
  chatState.sending = true;
  chatState.sendError = null;

  try {
    const message = await invoke<ChatMessage>("send_message", {
      convo: convoId,
      text: trimmed,
    });
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    if (chatState.activeConvoId === convoId) {
      const exists = chatState.messages.some((item) => item.id === message.id);
      chatState.messages = exists
        ? chatState.messages
        : [...chatState.messages, message];
    }
    const convo = chatState.convos.find((item) => item.id === convoId);
    if (convo) {
      upsertConvo({
        ...convo,
        lastText: message.text,
        lastSentAt: message.sentAt,
        lastSenderDid: message.senderDid,
      });
    }
    return true;
  } catch (error) {
    if (
      auth.status === "ready" &&
      auth.selection === selection &&
      chatState.activeConvoId === convoId
    ) {
      chatState.sendError = toAppError(error, "chat");
    }
    return false;
  } finally {
    chatState.sending = false;
  }
}

export async function openConvoWithMember(member: string): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;

  try {
    const convo = await invoke<ConvoSummary>("start_convo", { member });
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    upsertConvo(convo);
    await loadMessages(convo.id);
    return true;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.error = toAppError(error, "chat");
    }
    return false;
  }
}

export async function refreshChatUnread(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const selection = auth.selection;

  try {
    const counts = await invoke<ChatUnreadCounts>("get_chat_unread_counts");
    if (auth.selection !== selection) return;
    chatUnread.accepted = Math.max(0, counts.unreadAcceptedConvos);
    chatUnread.requests = Math.max(0, counts.unreadRequestConvos);
  } catch {
    // Background badge update; keep the last known counts.
  }
}

export function clearActiveConvo(): void {
  chatState.activeConvoId = null;
  chatState.messagesStatus = "idle";
  chatState.messages = [];
  chatState.messagesCursor = null;
  chatState.messagesError = null;
  chatState.messagesLoadMoreError = null;
  chatState.loadingMessagesMore = false;
  chatState.sendError = null;
}

export function clearChat(): void {
  chatState.status = "idle";
  chatState.convos = [];
  chatState.cursor = null;
  chatState.error = null;
  chatState.loadingMore = false;
  chatState.activeConvoId = null;
  chatState.messagesStatus = "idle";
  chatState.messages = [];
  chatState.messagesCursor = null;
  chatState.messagesError = null;
  chatState.messagesLoadMoreError = null;
  chatState.loadingMessagesMore = false;
  chatState.sending = false;
  chatState.sendError = null;
  chatUnread.accepted = 0;
  chatUnread.requests = 0;
}
