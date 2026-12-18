import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  clearThread,
  loadThread,
  loadThreadColumn,
  threadColumnState,
  threadState,
  updatePostInThreads,
} from "$lib/state/thread.svelte";

const POST_URI = "at://did:plc:alice/app.bsky.feed.post/focus";

function wirePost(id: string, text: string) {
  return {
    id,
    cid: "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
    author: { did: "did:plc:alice", handle: "alice.test", displayName: "Alice" },
    createdAt: "2026-01-01T00:00:00.000Z",
    text,
    stats: { replies: 0, reposts: 0, likes: 0 },
    liked: false,
    reposted: false,
    bookmarked: false,
  };
}

describe("thread state", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearThread();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    clearThread();
  });

  it("patches edited posts across focus, parents, and nested replies", async () => {
    const parentUri = "at://did:plc:alice/app.bsky.feed.post/parent";
    const replyUri = "at://did:plc:alice/app.bsky.feed.post/r1";
    invokeMock.mockResolvedValueOnce({
      focus: wirePost(POST_URI, "focus"),
      parents: [wirePost(parentUri, "parent")],
      replies: [
        {
          post: wirePost(replyUri, "reply"),
          replies: [],
        },
      ],
    });
    await loadThread(POST_URI);

    updatePostInThreads(replyUri, {
      cid: "bafyreiedited",
      text: "Edited reply",
    });

    expect(threadState.replies[0].post.text).toBe("Edited reply");
    expect(threadState.replies[0].post.cid).toBe("bafyreiedited");
    expect(threadState.focus?.text).toBe("focus");
  });

  it("loads focus, parents, and nested replies", async () => {
    invokeMock.mockResolvedValueOnce({
      focus: wirePost(POST_URI, "focus"),
      parents: [wirePost("at://did:plc:alice/app.bsky.feed.post/parent", "parent")],
      replies: [
        {
          post: wirePost("at://did:plc:alice/app.bsky.feed.post/r1", "reply"),
          replies: [
            {
              post: wirePost("at://did:plc:alice/app.bsky.feed.post/r2", "nested"),
              replies: [],
            },
          ],
        },
      ],
    });

    await loadThread(POST_URI);

    expect(invokeMock).toHaveBeenCalledWith("get_post_thread", {
      uri: POST_URI,
    });
    expect(threadState.status).toBe("ready");
    expect(threadState.focus?.text).toBe("focus");
    expect(threadState.parents[0].text).toBe("parent");
    expect(threadState.replies[0].replies[0].post.text).toBe("nested");
  });

  it("keeps thread columns isolated from the main thread view", async () => {
    const otherUri = "at://did:plc:alice/app.bsky.feed.post/other";
    invokeMock.mockImplementation(
      (_command: string, args?: { uri?: string }) =>
        Promise.resolve({
          focus: wirePost(
            args?.uri ?? POST_URI,
            args?.uri === otherUri ? "other" : "focus",
          ),
          parents: [],
          replies: [],
        }),
    );

    await loadThread(POST_URI);
    await loadThreadColumn("thread-1", otherUri);

    expect(threadState.focus?.text).toBe("focus");
    expect(threadState.uri).toBe(POST_URI);
    expect(threadColumnState("thread-1").focus?.text).toBe("other");
    expect(threadColumnState("thread-1").uri).toBe(otherUri);
  });

  it("stores errors and retries when forced", async () => {
    invokeMock.mockRejectedValueOnce(new Error("not found"));
    await loadThread(POST_URI);
    expect(threadState.status).toBe("error");
    expect(threadState.error?.detail).toBe("not found");

    invokeMock.mockResolvedValueOnce({
      focus: wirePost(POST_URI, "focus"),
      parents: [],
      replies: [],
    });
    await loadThread(POST_URI, true);
    expect(threadState.status).toBe("ready");
    expect(threadState.error).toBeNull();
  });
});
