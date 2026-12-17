import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/auth.svelte";
import { clearCompose, publishPost } from "$lib/compose.svelte";
import { nav } from "$lib/navigation.svelte";
import type { TimelinePost } from "$lib/post";

const post: TimelinePost = {
  id: "at://did:plc:alice/app.bsky.feed.post/p1",
  cid: "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
  author: {
    did: "did:plc:alice",
    name: "Alice",
    handle: "alice.test",
    initial: "A",
    tone: "teal",
  },
  createdAt: "2026-01-01T00:00:00.000Z",
  text: "Hello",
  stats: { replies: 0, reposts: 0, likes: 0 },
};

describe("compose", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearCompose();
    nav.view = { kind: "home" };
    nav.stack = [];
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
  });

  it("publishes a quote with the quoted record", async () => {
    invokeMock.mockResolvedValueOnce(
      "at://did:plc:alice/app.bsky.feed.post/new",
    );

    await publishPost(" Nice ", "quote", post);

    expect(invokeMock).toHaveBeenCalledWith("create_post", {
      text: "Nice",
      replyRoot: null,
      replyParent: null,
      quote: { uri: post.id, cid: post.cid },
    });
  });

  it("resolves the thread root before publishing a reply", async () => {
    const rootId = "at://did:plc:bob/app.bsky.feed.post/root";
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_post_thread") {
        return Promise.resolve({
          focus: { id: post.id, cid: post.cid },
          parents: [{ id: rootId, cid: "root-cid" }],
        });
      }
      return Promise.resolve("at://did:plc:alice/app.bsky.feed.post/new");
    });

    await publishPost("Reply", "reply", post);

    expect(invokeMock).toHaveBeenCalledWith("get_post_thread", {
      uri: post.id,
    });
    expect(invokeMock).toHaveBeenCalledWith("create_post", {
      text: "Reply",
      replyRoot: { uri: rootId, cid: "root-cid" },
      replyParent: { uri: post.id, cid: post.cid },
      quote: null,
    });
  });

  it("rejects empty posts and surfaces API errors", async () => {
    await expect(publishPost("  ", "new", null)).rejects.toMatchObject({
      code: "compose",
    });
    expect(invokeMock).not.toHaveBeenCalled();

    invokeMock.mockRejectedValueOnce({ code: "compose", detail: "denied" });
    await expect(publishPost("Hello", "new", null)).rejects.toMatchObject({
      code: "compose",
      detail: "denied",
    });
  });
});
