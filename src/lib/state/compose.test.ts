import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  clearCompose,
  composeState,
  openComposer,
  openReply,
  publishPost,
} from "$lib/state/compose.svelte";
import { nav } from "$lib/state/navigation.svelte";
import type { TimelinePost } from "$lib/domain/post";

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

const created = {
  uri: "at://did:plc:alice/app.bsky.feed.post/new",
  cid: "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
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
    invokeMock.mockResolvedValueOnce(created);

    await publishPost(" Nice ", "quote", post);

    expect(invokeMock).toHaveBeenCalledWith("create_post", {
      text: "Nice",
      replyRoot: null,
      replyParent: null,
      quote: { uri: post.id, cid: post.cid },
      images: [],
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
      return Promise.resolve(created);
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
      images: [],
    });
  });

  it("does not open a reply for a post with replies disabled", () => {
    openReply({ ...post, replyDisabled: true });
    expect(composeState.open).toBe(false);
    expect(composeState.target).toBeNull();
  });

  it("opens a new composer with a hashtag prefill", () => {
    openComposer("  #urara  ");
    expect(composeState.open).toBe(true);
    expect(composeState.mode).toBe("new");
    expect(composeState.prefill).toMatchObject({ text: "#urara" });

    openReply(post);
    expect(composeState.prefill).toBeNull();
  });

  it("uses the latest edited post CID when replying", async () => {
    const editedCid = "bafyreiedited";
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_post_thread") {
        return Promise.resolve({
          focus: { id: post.id, cid: editedCid },
          parents: [],
        });
      }
      return Promise.resolve(created);
    });

    await publishPost("Reply", "reply", post);

    expect(invokeMock).toHaveBeenCalledWith("create_post", {
      text: "Reply",
      replyRoot: { uri: post.id, cid: editedCid },
      replyParent: { uri: post.id, cid: editedCid },
      quote: null,
      images: [],
    });
  });

  it("publishes images and allows an empty caption", async () => {
    invokeMock.mockResolvedValueOnce(created);
    const images = [
      {
        data: "aGVsbG8=",
        mimeType: "image/png",
        alt: "Greeting",
        width: 10,
        height: 10,
      },
    ];

    const result = await publishPost("", "new", null, { images });

    expect(result).toEqual(created);
    expect(invokeMock).toHaveBeenCalledWith("create_post", {
      text: "",
      replyRoot: null,
      replyParent: null,
      quote: null,
      images,
    });
  });

  it("chains thread posts without resolving the root again", async () => {
    invokeMock.mockResolvedValueOnce(created);
    const replyRoot = { uri: post.id, cid: post.cid ?? "" };

    await publishPost("Second", "new", null, {
      images: [],
      replyRoot,
      replyParent: created,
    });

    expect(invokeMock).not.toHaveBeenCalledWith(
      "get_post_thread",
      expect.anything(),
    );
    expect(invokeMock).toHaveBeenCalledWith("create_post", {
      text: "Second",
      replyRoot,
      replyParent: { uri: created.uri, cid: created.cid },
      quote: null,
      images: [],
    });
  });

  it("publishes a poll with trimmed options and an end time", async () => {
    const pollUrl = "https://poll.tokimeki.tech/p/did:plc:alice/poll1?options=2";
    invokeMock.mockResolvedValueOnce({ ...created, pollUrl });
    const now = vi
      .spyOn(Date, "now")
      .mockReturnValue(Date.parse("2026-01-01T00:00:00.000Z"));
    try {
      const result = await publishPost("Vote", "new", null, {
        images: [],
        poll: { options: [" Yes ", "No", "  "], duration: "1d" },
      });

      expect(result.pollUrl).toBe(pollUrl);
      expect(invokeMock).toHaveBeenCalledWith("create_post", {
        text: "Vote",
        replyRoot: null,
        replyParent: null,
        quote: null,
        images: [],
        poll: {
          options: ["Yes", "No"],
          endsAt: "2026-01-02T00:00:00.000Z",
        },
      });
    } finally {
      now.mockRestore();
    }
  });

  it("publishes media-only posts without text", async () => {
    invokeMock.mockResolvedValueOnce({ ...created, pollUrl: "https://poll.tokimeki.tech/p/1" });
    const now = vi
      .spyOn(Date, "now")
      .mockReturnValue(Date.parse("2026-01-01T00:00:00.000Z"));
    try {
      await publishPost("", "new", null, {
        images: [],
        poll: { options: ["Yes", "No"], duration: "1d" },
      });
      expect(invokeMock).toHaveBeenCalledWith("create_post", expect.objectContaining({
        text: "",
        poll: {
          options: ["Yes", "No"],
          endsAt: "2026-01-02T00:00:00.000Z",
        },
      }));
    } finally {
      now.mockRestore();
    }
  });

  it("rejects empty posts and surfaces API errors", async () => {
    await expect(publishPost("  ", "new", null)).rejects.toMatchObject({
      code: "composeEmpty",
    });
    expect(invokeMock).not.toHaveBeenCalled();

    invokeMock.mockRejectedValueOnce({ code: "compose", detail: "denied" });
    await expect(publishPost("Hello", "new", null)).rejects.toMatchObject({
      code: "compose",
      detail: "denied",
    });
  });
});
