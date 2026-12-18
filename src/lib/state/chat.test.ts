import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  chatState,
  chatUnread,
  clearChat,
  loadConvos,
  loadMessages,
  refreshChatUnread,
  sendChatMessage,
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
});
