import {
  getChatLog,
  getChatUnreadCounts,
  getConvoMembers as requestGetConvoMembers,
  getMessages,
  acceptConvo as requestAcceptConvo,
  listConvoRequests as requestListConvoRequests,
  listConvos,
  addGroupMembers as requestAddGroupMembers,
  addMessageReaction as requestAddReaction,
  approveJoinRequest as requestApproveJoinRequest,
  createGroupChat as requestCreateGroupChat,
  createGroupJoinLink as requestCreateJoinLink,
  deleteMessageForSelf as requestDeleteMessage,
  disableGroupJoinLink as requestDisableJoinLink,
  editGroupName as requestEditGroupName,
  editGroupJoinLink as requestEditJoinLink,
  enableGroupJoinLink as requestEnableJoinLink,
  joinGroup as requestJoinGroup,
  leaveConvo as requestLeaveConvo,
  listJoinRequests as requestListJoinRequests,
  markConvoRead as requestMarkConvoRead,
  markJoinRequestsRead as requestMarkJoinRequestsRead,
  rejectJoinRequest as requestRejectJoinRequest,
  removeGroupMember as requestRemoveGroupMember,
  removeMessageReaction as requestRemoveReaction,
  sendMessage,
  setConvoMuted as requestSetConvoMuted,
  setGroupLocked as requestSetGroupLocked,
  startConvo,
  withdrawJoinRequest as requestWithdrawJoinRequest,
} from "$lib/api/chat";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import {
  resetChatNotificationBaseline,
  trackChatUnread,
} from "$lib/state/desktopNotifications.svelte";
import type {
  ChatJoinLink,
  ChatJoinRequestPage,
  ChatMemberPage,
  ChatMessage,
  ChatStatus,
  ConvoSummary,
  GroupJoinResult,
} from "$lib/domain/chatModel";
import { toAppError, type AppError } from "$lib/domain/errors";

export type {
  ChatMember,
  ChatMessage,
  ChatStatus,
  ConvoSummary,
} from "$lib/domain/chatModel";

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
  requestConvos: ConvoSummary[];
  requestsCursor: string | null;
  requestsStatus: ChatStatus;
  requestsError: AppError | null;
  requestsLoadingMore: boolean;
  activeConvoId: string | null;
  messagesStatus: ChatStatus;
  messages: ChatMessage[];
  messagesCursor: string | null;
  messagesError: AppError | null;
  messagesLoadMoreError: AppError | null;
  loadingMessagesMore: boolean;
  sending: boolean;
  sendError: AppError | null;
  reacting: string | null;
  actionError: AppError | null;
}>({
  status: "idle",
  convos: [],
  cursor: null,
  error: null,
  loadingMore: false,
  requestConvos: [],
  requestsCursor: null,
  requestsStatus: "idle",
  requestsError: null,
  requestsLoadingMore: false,
  activeConvoId: null,
  messagesStatus: "idle",
  messages: [],
  messagesCursor: null,
  messagesError: null,
  messagesLoadMoreError: null,
  loadingMessagesMore: false,
  sending: false,
  sendError: null,
  reacting: null,
  actionError: null,
});

function replaceMessage(message: ChatMessage): void {
  const index = chatState.messages.findIndex((item) => item.id === message.id);
  if (index === -1) return;
  const next = [...chatState.messages];
  next[index] = message;
  chatState.messages = next;
}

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
    const page = await listConvos(null);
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
    const page = await listConvos(chatState.cursor);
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

export async function loadConvoRequests(force = false): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (chatState.requestsStatus === "loading") return;
  if (chatState.requestsStatus === "ready" && !force) return;

  const selection = auth.selection;
  chatState.requestsStatus = "loading";
  chatState.requestsError = null;

  try {
    const page = await requestListConvoRequests(null);
    if (auth.status !== "ready" || auth.selection !== selection) return;
    chatState.requestConvos = page.convos;
    chatState.requestsCursor = page.cursor ?? null;
    chatState.requestsStatus = "ready";
  } catch (error) {
    if (auth.status !== "ready" || auth.selection !== selection) return;
    chatState.requestsError = toAppError(error, "chat");
    chatState.requestsStatus = "error";
  }
}

export async function loadMoreConvoRequests(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (
    chatState.requestsStatus !== "ready" ||
    chatState.requestsLoadingMore ||
    !chatState.requestsCursor
  ) {
    return;
  }

  const selection = auth.selection;
  chatState.requestsLoadingMore = true;

  try {
    const page = await requestListConvoRequests(chatState.requestsCursor);
    if (auth.status !== "ready" || auth.selection !== selection) return;
    const existing = new Set(chatState.requestConvos.map((convo) => convo.id));
    const next = page.convos.filter((convo) => !existing.has(convo.id));
    chatState.requestConvos = [...chatState.requestConvos, ...next];
    chatState.requestsCursor = page.cursor ?? null;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.requestsError = toAppError(error, "chat");
    }
  } finally {
    chatState.requestsLoadingMore = false;
  }
}

export async function acceptConvoRequest(convoId: string): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;
  chatState.actionError = null;
  try {
    await requestAcceptConvo(convoId);
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    chatState.requestConvos = chatState.requestConvos.filter(
      (convo) => convo.id !== convoId,
    );
    await loadConvos(true);
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    await loadMessages(convoId);
    void refreshChatUnread();
    return true;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
    return false;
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
    const page = await getMessages(convoId, null);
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
    const page = await getMessages(convoId, chatState.messagesCursor);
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
    const updated = await requestMarkConvoRead(convoId, messageId);
    if (auth.status !== "ready" || auth.selection !== selection) return;
    if (updated?.id) upsertConvo({ ...updated, unreadCount: 0 });
    void refreshChatUnread();
  } catch {
    // Read receipts are best-effort; the next load retries.
  }
}

export async function sendChatMessage(
  text: string,
  replyToId: string | null = null,
): Promise<boolean> {
  const convoId = chatState.activeConvoId;
  const trimmed = text.trim();
  if (!convoId || !trimmed || chatState.sending) return false;
  if (!isTauriRuntime() || auth.status !== "ready") return false;

  const selection = auth.selection;
  chatState.sending = true;
  chatState.sendError = null;

  try {
    const message = await sendMessage(convoId, trimmed, replyToId);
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
    const convo = await startConvo(member);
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
    const counts = await getChatUnreadCounts();
    if (auth.selection !== selection) return;
    chatUnread.accepted = Math.max(0, counts.unreadAcceptedConvos);
    chatUnread.requests = Math.max(0, counts.unreadRequestConvos);
    trackChatUnread(chatUnread.accepted, chatUnread.requests);
  } catch {
    // Background badge update; keep the last known counts.
  }
}

export async function toggleMessageReaction(
  convoId: string,
  message: ChatMessage,
  value: string,
): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready" || chatState.reacting) return;
  const myDid = auth.account?.did;
  const mine = (message.reactions ?? []).some(
    (reaction) => reaction.value === value && reaction.senderDid === myDid,
  );
  const key = `${message.id}:${value}`;
  const selection = auth.selection;
  chatState.reacting = key;
  chatState.actionError = null;
  try {
    const updated = mine
      ? await requestRemoveReaction(convoId, message.id, value)
      : await requestAddReaction(convoId, message.id, value);
    if (auth.status !== "ready" || auth.selection !== selection) return;
    if (chatState.activeConvoId === convoId) replaceMessage(updated);
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
  } finally {
    if (chatState.reacting === key) chatState.reacting = null;
  }
}

export async function createGroupChat(
  name: string,
  members: string[],
): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;
  chatState.actionError = null;
  try {
    const convo = await requestCreateGroupChat(name.trim(), members);
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    upsertConvo(convo);
    await loadMessages(convo.id);
    return true;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
    return false;
  }
}

async function updateActiveGroup(
  convoId: string,
  request: () => Promise<ConvoSummary>,
): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;
  chatState.actionError = null;
  try {
    const updated = await request();
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    upsertConvo(updated);
    return true;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
    return false;
  }
}

export function renameGroupChat(
  convoId: string,
  name: string,
): Promise<boolean> {
  return updateActiveGroup(convoId, () =>
    requestEditGroupName(convoId, name.trim()),
  );
}

export function addGroupMember(
  convoId: string,
  member: string,
): Promise<boolean> {
  return updateActiveGroup(convoId, () =>
    requestAddGroupMembers(convoId, [member]),
  );
}

export function removeGroupMember(
  convoId: string,
  memberDid: string,
): Promise<boolean> {
  return updateActiveGroup(convoId, () =>
    requestRemoveGroupMember(convoId, memberDid),
  );
}

export function fetchGroupMembers(
  convoId: string,
  cursor: string | null = null,
): Promise<ChatMemberPage> {
  return requestGetConvoMembers(convoId, cursor);
}

export async function leaveChatConvo(convoId: string): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;
  chatState.actionError = null;
  try {
    await requestLeaveConvo(convoId);
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    chatState.convos = chatState.convos.filter((convo) => convo.id !== convoId);
    if (chatState.activeConvoId === convoId) clearActiveConvo();
    void refreshChatUnread();
    return true;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
    return false;
  }
}

export function leaveGroupChat(convoId: string): Promise<boolean> {
  return leaveChatConvo(convoId);
}

export function setGroupChatLocked(
  convoId: string,
  locked: boolean,
): Promise<boolean> {
  return updateActiveGroup(convoId, () =>
    requestSetGroupLocked(convoId, locked),
  );
}

/** Mute or unmute notifications for a conversation. */
export async function setConvoMuted(
  convoId: string,
  muted: boolean,
): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;
  chatState.actionError = null;
  try {
    const updated = await requestSetConvoMuted(convoId, muted);
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    upsertConvo(updated);
    return true;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
    return false;
  }
}

export async function deleteMessageForSelf(
  convoId: string,
  messageId: string,
): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;
  chatState.actionError = null;
  try {
    await requestDeleteMessage(convoId, messageId);
    if (auth.status !== "ready" || auth.selection !== selection) return false;
    if (chatState.activeConvoId === convoId) {
      chatState.messages = chatState.messages.filter(
        (message) => message.id !== messageId,
      );
    }
    return true;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
    return false;
  }
}

async function updateGroupJoinLink(
  convoId: string,
  request: () => Promise<ChatJoinLink>,
): Promise<ChatJoinLink | null> {
  if (!isTauriRuntime() || auth.status !== "ready") return null;
  const selection = auth.selection;
  chatState.actionError = null;
  try {
    const joinLink = await request();
    if (auth.status !== "ready" || auth.selection !== selection) return null;
    const convo = chatState.convos.find((item) => item.id === convoId);
    if (convo) upsertConvo({ ...convo, joinLink });
    return joinLink;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
    return null;
  }
}

export function createGroupJoinLink(
  convoId: string,
  joinRule: string,
  requireApproval: boolean,
): Promise<ChatJoinLink | null> {
  return updateGroupJoinLink(convoId, () =>
    requestCreateJoinLink(convoId, joinRule, requireApproval),
  );
}

export function editGroupJoinLink(
  convoId: string,
  joinRule: string,
  requireApproval: boolean,
): Promise<ChatJoinLink | null> {
  return updateGroupJoinLink(convoId, () =>
    requestEditJoinLink(convoId, joinRule, requireApproval),
  );
}

export function enableGroupJoinLink(
  convoId: string,
): Promise<ChatJoinLink | null> {
  return updateGroupJoinLink(convoId, () =>
    requestEnableJoinLink(convoId),
  );
}

export function disableGroupJoinLink(
  convoId: string,
): Promise<ChatJoinLink | null> {
  return updateGroupJoinLink(convoId, () =>
    requestDisableJoinLink(convoId),
  );
}

export function fetchJoinRequests(
  convoId: string,
  cursor: string | null = null,
): Promise<ChatJoinRequestPage> {
  return requestListJoinRequests(convoId, cursor);
}

export async function approveGroupJoinRequest(
  convoId: string,
  memberDid: string,
): Promise<ConvoSummary | null> {
  if (!isTauriRuntime() || auth.status !== "ready") return null;
  const selection = auth.selection;
  chatState.actionError = null;
  try {
    const updated = await requestApproveJoinRequest(convoId, memberDid);
    if (auth.status !== "ready" || auth.selection !== selection) return null;
    upsertConvo(updated);
    return updated;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
    return null;
  }
}

export async function rejectGroupJoinRequest(
  convoId: string,
  memberDid: string,
): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;
  chatState.actionError = null;
  try {
    await requestRejectJoinRequest(convoId, memberDid);
    return auth.status === "ready" && auth.selection === selection;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
    return false;
  }
}

export async function markGroupJoinRequestsRead(convoId: string): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  const selection = auth.selection;
  try {
    await requestMarkJoinRequestsRead(convoId);
    if (auth.status !== "ready" || auth.selection !== selection) return;
    const convo = chatState.convos.find((item) => item.id === convoId);
    if (convo && convo.joinRequestCount) {
      upsertConvo({ ...convo, joinRequestCount: 0 });
    }
  } catch {
    // Marking request notifications read is best-effort.
  }
}

export async function joinGroupByLink(
  link: string,
): Promise<GroupJoinResult | null> {
  if (!isTauriRuntime() || auth.status !== "ready") return null;
  const selection = auth.selection;
  chatState.actionError = null;
  try {
    const result = await requestJoinGroup(link.trim());
    if (auth.status !== "ready" || auth.selection !== selection) return null;
    if (result.convo) {
      upsertConvo(result.convo);
      await loadConvos(true);
      await loadMessages(result.convo.id);
    }
    return result;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
    return null;
  }
}

export async function withdrawGroupJoinRequest(
  convoId: string,
): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;
  chatState.actionError = null;
  try {
    await requestWithdrawJoinRequest(convoId);
    return auth.status === "ready" && auth.selection === selection;
  } catch (error) {
    if (auth.status === "ready" && auth.selection === selection) {
      chatState.actionError = toAppError(error, "chat");
    }
    return false;
  }
}

let chatLogCursor: string | null = null;
let chatLogSeeded = false;
let chatLogBusy = false;

async function refreshConvosFromLog(selection: number): Promise<void> {
  try {
    const page = await listConvos(null);
    if (auth.status !== "ready" || auth.selection !== selection) return;
    const seen = new Set(page.convos.map((convo) => convo.id));
    chatState.convos = [
      ...page.convos,
      ...chatState.convos.filter((convo) => !seen.has(convo.id)),
    ];
    chatState.cursor = page.cursor ?? chatState.cursor;
    chatState.status = "ready";
  } catch {
    // Background sync; the next poll retries.
  }
}

async function refreshActiveMessagesFromLog(
  convoId: string,
  selection: number,
): Promise<void> {
  try {
    const page = await getMessages(convoId, null);
    if (
      auth.status !== "ready" ||
      auth.selection !== selection ||
      chatState.activeConvoId !== convoId
    ) {
      return;
    }
    const latest = chronological(page.messages);
    const merged = new Map(chatState.messages.map((item) => [item.id, item]));
    for (const message of latest) merged.set(message.id, message);
    chatState.messages = [...merged.values()].sort((a, b) =>
      a.sentAt.localeCompare(b.sentAt),
    );
    const last = chatState.messages.at(-1);
    if (last) void markConvoRead(convoId, last.id);
  } catch {
    // Background sync; the next poll retries.
  }
}

/**
 * Poll the chat service event log and refresh conversations when new events
 * arrive. The initial call only records the latest cursor.
 */
export async function syncChatLog(): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready" || chatLogBusy) return;
  if (document.visibilityState !== "visible") return;
  const selection = auth.selection;
  chatLogBusy = true;
  try {
    const page = await getChatLog(chatLogSeeded ? chatLogCursor : null);
    if (auth.status !== "ready" || auth.selection !== selection) return;
    if (!chatLogSeeded) {
      chatLogSeeded = true;
      chatLogCursor = page.cursor ?? null;
      return;
    }
    const nextCursor = page.cursor ?? chatLogCursor;
    const advanced = nextCursor !== chatLogCursor;
    chatLogCursor = nextCursor;
    if (!advanced || page.logs.length === 0) return;
    const activeId = chatState.activeConvoId;
    const activeAffected =
      Boolean(activeId) &&
      page.logs.some(
        (log) =>
          log &&
          typeof log === "object" &&
          (log as { convoId?: unknown }).convoId === activeId,
      );
    await refreshConvosFromLog(selection);
    if (activeId && activeAffected) {
      await refreshActiveMessagesFromLog(activeId, selection);
    }
    void refreshChatUnread();
  } catch {
    // Background poll; ignore transient failures.
  } finally {
    chatLogBusy = false;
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
  resetChatNotificationBaseline();
  chatLogCursor = null;
  chatLogSeeded = false;
  chatLogBusy = false;
  chatState.status = "idle";
  chatState.convos = [];
  chatState.cursor = null;
  chatState.error = null;
  chatState.loadingMore = false;
  chatState.requestConvos = [];
  chatState.requestsCursor = null;
  chatState.requestsStatus = "idle";
  chatState.requestsError = null;
  chatState.requestsLoadingMore = false;
  chatState.activeConvoId = null;
  chatState.messagesStatus = "idle";
  chatState.messages = [];
  chatState.messagesCursor = null;
  chatState.messagesError = null;
  chatState.messagesLoadMoreError = null;
  chatState.loadingMessagesMore = false;
  chatState.sending = false;
  chatState.sendError = null;
  chatState.reacting = null;
  chatState.actionError = null;
  chatUnread.accepted = 0;
  chatUnread.requests = 0;
}
