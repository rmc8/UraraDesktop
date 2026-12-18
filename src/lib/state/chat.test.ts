import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  acceptConvoRequest,
  addGroupMember,
  chatState,
  chatUnread,
  clearChat,
  createGroupChat,
  fetchGroupMembers,
  leaveGroupChat,
  loadConvoRequests,
  loadConvos,
  loadMessages,
  refreshChatUnread,
  removeGroupMember,
  renameGroupChat,
  sendChatMessage,
  setConvoMuted,
  toggleMessageReaction,
} from "$lib/state/chat.svelte";

const member = {
  did: "did:plc:alice",
  handle: "alice.test",
  displayName: "Alice",
};

const convo = {
  id: "convo-1",
  members: [member, { did: "did:plc:me", handle: "me.test" }],
  lastText: "Old",
  lastSentAt: "2026-01-01T00:00:00.000Z",
  lastSenderDid: "did:plc:alice",
  unreadCount: 2,
  muted: false,
};

// The API returns newest-first pages.
const newestFirstMessages = [
  {
    id: "m2",
    senderDid: "did:plc:me",
    text: "Second",
    sentAt: "2026-01-01T00:00:02.000Z",
  },
  {
    id: "m1",
    senderDid: "did:plc:alice",
    text: "First",
    sentAt: "2026-01-01T00:00:01.000Z",
  },
];

describe("chat state", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearChat();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
    auth.account = {
      did: "did:plc:me",
      handle: "me.test",
    };
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    auth.account = null;
    clearChat();
  });

  it("loads conversations and unread counts", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "list_convos") {
        return Promise.resolve({ convos: [convo], cursor: "next" });
      }
      return Promise.resolve({
        unreadAcceptedConvos: 2,
        unreadRequestConvos: 1,
      });
    });

    await loadConvos();
    await refreshChatUnread();

    expect(chatState.status).toBe("ready");
    expect(chatState.convos[0].id).toBe("convo-1");
    expect(chatUnread.accepted).toBe(2);
    expect(chatUnread.requests).toBe(1);
  });

  it("loads messages chronologically and marks the convo read", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_messages") {
        return Promise.resolve({ messages: newestFirstMessages, cursor: "older" });
      }
      if (command === "mark_convo_read") {
        return Promise.resolve({ ...convo, unreadCount: 0 });
      }
      if (command === "get_chat_unread_counts") {
        return Promise.resolve({ unreadAcceptedConvos: 0, unreadRequestConvos: 0 });
      }
      if (command === "list_convos") {
        return Promise.resolve({ convos: [convo], cursor: null });
      }
      return Promise.resolve(undefined);
    });
    await loadConvos();

    await loadMessages("convo-1");
    await Promise.resolve();

    expect(chatState.messages.map((message) => message.text)).toEqual([
      "First",
      "Second",
    ]);
    expect(chatState.messagesCursor).toBe("older");
    expect(chatState.messagesStatus).toBe("ready");
    expect(invokeMock).toHaveBeenCalledWith("mark_convo_read", {
      convo: "convo-1",
      message: "m2",
    });
  });

  it("sends a message, appends it, and updates the conversation preview", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "list_convos") {
        return Promise.resolve({ convos: [convo], cursor: null });
      }
      if (command === "get_messages") {
        return Promise.resolve({ messages: newestFirstMessages, cursor: null });
      }
      if (command === "mark_convo_read") {
        return Promise.resolve({ ...convo, unreadCount: 0 });
      }
      if (command === "send_message") {
        return Promise.resolve({
          id: "m3",
          senderDid: "did:plc:me",
          text: "Third",
          sentAt: "2026-01-01T00:00:03.000Z",
        });
      }
      return Promise.resolve(undefined);
    });
    await loadConvos();
    await loadMessages("convo-1");

    const ok = await sendChatMessage("  Third  ");

    expect(ok).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("send_message", {
      convo: "convo-1",
      text: "Third",
    });
    expect(chatState.messages.at(-1)?.text).toBe("Third");
    expect(chatState.convos[0].lastText).toBe("Third");
  });

  it("toggles a message reaction through add and remove", async () => {
    const message = {
      id: "m1",
      senderDid: "did:plc:alice",
      text: "First",
      sentAt: "2026-01-01T00:00:01.000Z",
      reactions: [],
    };
    invokeMock.mockImplementation((command: string) => {
      if (command === "list_convos") return Promise.resolve({ convos: [convo] });
      if (command === "get_messages") {
        return Promise.resolve({ messages: [...newestFirstMessages] });
      }
      if (command === "mark_convo_read") {
        return Promise.resolve({ ...convo, unreadCount: 0 });
      }
      if (command === "add_message_reaction") {
        return Promise.resolve({
          ...message,
          reactions: [
            {
              value: "👍",
              senderDid: "did:plc:me",
              createdAt: "2026-01-01T00:00:02.000Z",
            },
          ],
        });
      }
      return Promise.resolve(undefined);
    });
    await loadConvos();
    await loadMessages("convo-1");

    await toggleMessageReaction("convo-1", message, "👍");

    expect(invokeMock).toHaveBeenCalledWith("add_message_reaction", {
      convo: "convo-1",
      message: "m1",
      value: "👍",
    });
    expect(
      chatState.messages.find((item) => item.id === "m1")?.reactions,
    ).toHaveLength(1);

    const reacted = chatState.messages.find((item) => item.id === "m1")!;
    invokeMock.mockResolvedValueOnce({ ...message, reactions: [] });
    await toggleMessageReaction("convo-1", reacted, "👍");

    expect(invokeMock).toHaveBeenCalledWith("remove_message_reaction", {
      convo: "convo-1",
      message: "m1",
      value: "👍",
    });
    expect(
      chatState.messages.find((item) => item.id === "m1")?.reactions,
    ).toEqual([]);
  });

  it("creates a group chat and renames/manages its members", async () => {
    const group = {
      ...convo,
      id: "group-1",
      kind: "group" as const,
      name: "Team",
      memberCount: 3,
    };
    invokeMock.mockImplementation((command: string) => {
      if (command === "create_group_chat") return Promise.resolve(group);
      if (command === "get_messages") return Promise.resolve({ messages: [] });
      if (command === "edit_group_name") {
        return Promise.resolve({ ...group, name: "Renamed" });
      }
      if (command === "add_group_members") {
        return Promise.resolve({ ...group, memberCount: 4 });
      }
      if (command === "remove_group_member") {
        return Promise.resolve({ ...group, memberCount: 2 });
      }
      if (command === "get_convo_members") {
        return Promise.resolve({
          members: [member],
          cursor: "more",
        });
      }
      if (command === "leave_convo") return Promise.resolve(undefined);
      return Promise.resolve(undefined);
    });

    expect(await createGroupChat(" Team ", ["alice.test"])).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("create_group_chat", {
      name: "Team",
      members: ["alice.test"],
    });
    expect(chatState.convos[0]?.id).toBe("group-1");

    expect(await renameGroupChat("group-1", " Renamed ")).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("edit_group_name", {
      convo: "group-1",
      name: "Renamed",
    });
    expect(chatState.convos[0]?.name).toBe("Renamed");

    expect(await addGroupMember("group-1", "bob.test")).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("add_group_members", {
      convo: "group-1",
      members: ["bob.test"],
    });

    expect(await removeGroupMember("group-1", "did:plc:bob")).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("remove_group_member", {
      convo: "group-1",
      member: "did:plc:bob",
    });

    const page = await fetchGroupMembers("group-1");
    expect(invokeMock).toHaveBeenCalledWith("get_convo_members", {
      convo: "group-1",
      cursor: null,
    });
    expect(page.members).toHaveLength(1);
    expect(page.cursor).toBe("more");

    expect(await leaveGroupChat("group-1")).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("leave_convo", {
      convo: "group-1",
    });
    expect(chatState.convos).toEqual([]);
    expect(chatState.activeConvoId).toBeNull();
  });

  it("loads and accepts a message request", async () => {
    const request = { ...convo, id: "request-1", unreadCount: 1 };
    invokeMock.mockImplementation((command: string) => {
      if (command === "list_convo_requests") {
        return Promise.resolve({ convos: [request], cursor: null });
      }
      if (command === "accept_convo") return Promise.resolve(undefined);
      if (command === "list_convos") {
        return Promise.resolve({ convos: [convo, request], cursor: null });
      }
      if (command === "get_messages") {
        return Promise.resolve({ messages: [], cursor: null });
      }
      if (command === "mark_convo_read") {
        return Promise.resolve({ ...request, unreadCount: 0 });
      }
      if (command === "get_chat_unread_counts") {
        return Promise.resolve({
          unreadAcceptedConvos: 0,
          unreadRequestConvos: 0,
        });
      }
      return Promise.resolve(undefined);
    });

    await loadConvoRequests();
    expect(invokeMock).toHaveBeenCalledWith("list_convo_requests", {
      cursor: null,
    });
    expect(chatState.requestConvos.map((item) => item.id)).toEqual([
      "request-1",
    ]);

    expect(await acceptConvoRequest("request-1")).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("accept_convo", {
      convo: "request-1",
    });
    expect(chatState.requestConvos).toEqual([]);
    expect(chatState.convos.map((item) => item.id)).toEqual([
      "convo-1",
      "request-1",
    ]);
    expect(chatState.activeConvoId).toBe("request-1");
  });

  it("keeps the draft on send failure and reports the error", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "list_convos") return Promise.resolve({ convos: [convo] });
      if (command === "get_messages") {
        return Promise.resolve({ messages: newestFirstMessages });
      }
      if (command === "mark_convo_read") {
        return Promise.resolve({ ...convo, unreadCount: 0 });
      }
      if (command === "send_message") {
        return Promise.reject(new Error("offline"));
      }
      return Promise.resolve({ unreadAcceptedConvos: 0, unreadRequestConvos: 0 });
    });
    await loadConvos();
    await loadMessages("convo-1");

    const ok = await sendChatMessage("Third");

    expect(ok).toBe(false);
    expect(chatState.sendError?.detail).toBe("offline");
    expect(chatState.messages).toHaveLength(2);
  });

  it("mutes and unmutes a conversation", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "list_convos") {
        return Promise.resolve({ convos: [convo], cursor: null });
      }
      if (command === "set_convo_muted") {
        return Promise.resolve({ ...convo, muted: true });
      }
      return Promise.resolve({ unreadAcceptedConvos: 0, unreadRequestConvos: 0 });
    });
    await loadConvos();

    expect(await setConvoMuted("convo-1", true)).toBe(true);

    expect(invokeMock).toHaveBeenCalledWith("set_convo_muted", {
      convo: "convo-1",
      muted: true,
    });
    expect(chatState.convos[0]?.muted).toBe(true);
  });
});
