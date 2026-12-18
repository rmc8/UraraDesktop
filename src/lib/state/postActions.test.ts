import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import { clearProfile, profileState } from "$lib/state/profile.svelte";
import type { TimelinePost } from "$lib/domain/post";
import {
  actionFor,
  blockPostAuthor,
  clearPostActions,
  deletePost,
  mutePostAuthor,
  toggleBookmark,
  toggleLike,
  togglePinPost,
  toggleRepost,
} from "$lib/state/postActions.svelte";

const post: TimelinePost = {
  id: "at://did:plc:alice/app.bsky.feed.post/1",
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
  liked: false,
  reposted: false,
  bookmarked: false,
};

describe("post actions", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearPostActions();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    auth.account = null;
    clearProfile();
    clearPostActions();
  });

  it("likes and unlikes via record commands", async () => {
    invokeMock.mockResolvedValueOnce("at://did:plc:alice/app.bsky.feed.like/l1");

    await toggleLike(post);
    expect(invokeMock).toHaveBeenLastCalledWith("like_post", {
      uri: post.id,
      cid: post.cid,
    });
    expect(actionFor(post).liked).toBe(true);
    expect(actionFor(post).likeUri).toBe(
      "at://did:plc:alice/app.bsky.feed.like/l1",
    );

    invokeMock.mockResolvedValueOnce(undefined);
    await toggleLike(post);
    expect(invokeMock).toHaveBeenLastCalledWith("unlike_post", {
      uri: "at://did:plc:alice/app.bsky.feed.like/l1",
    });
    expect(actionFor(post).liked).toBe(false);
    expect(actionFor(post).likeUri).toBeNull();
  });

  it("rolls back and records an error when an action fails", async () => {
    invokeMock.mockRejectedValueOnce(new Error("offline"));

    await toggleRepost(post);

    expect(actionFor(post).reposted).toBe(false);
    expect(actionFor(post).pendingRepost).toBe(false);
    expect(actionFor(post).error?.detail).toBe("offline");
  });

  it("toggles bookmarks with the post subject", async () => {
    invokeMock.mockResolvedValueOnce(undefined);
    await toggleBookmark(post);
    expect(invokeMock).toHaveBeenLastCalledWith("bookmark_post", {
      uri: post.id,
      cid: post.cid,
    });
    expect(actionFor(post).bookmarked).toBe(true);

    invokeMock.mockResolvedValueOnce(undefined);
    await toggleBookmark(post);
    expect(invokeMock).toHaveBeenLastCalledWith("unbookmark_post", {
      uri: post.id,
    });
    expect(actionFor(post).bookmarked).toBe(false);
  });

  it("deletes own posts and reports failures", async () => {
    invokeMock.mockResolvedValueOnce(undefined);
    await deletePost(post);
    expect(invokeMock).toHaveBeenCalledWith("delete_post", { uri: post.id });
    expect(actionFor(post).pendingDelete).toBe(false);

    invokeMock.mockRejectedValueOnce({ code: "postAction", detail: "denied" });
    await deletePost(post);
    expect(actionFor(post).pendingDelete).toBe(false);
    expect(actionFor(post).error?.detail).toBe("denied");
  });

  it("mutes and blocks post authors via moderation commands", async () => {
    invokeMock.mockResolvedValueOnce(undefined);
    await mutePostAuthor(post);
    expect(invokeMock).toHaveBeenCalledWith("mute_actor", {
      actor: post.author.did,
    });
    expect(actionFor(post).error).toBeNull();

    invokeMock.mockResolvedValueOnce(
      "at://did:plc:alice/app.bsky.graph.block/b1",
    );
    await blockPostAuthor(post);
    expect(invokeMock).toHaveBeenCalledWith("block_actor", {
      did: post.author.did,
    });

    invokeMock.mockRejectedValueOnce({ code: "moderation", detail: "denied" });
    await blockPostAuthor(post);
    expect(actionFor(post).error?.detail).toBe("denied");
  });

  it("pins and unpins own posts on the profile", async () => {
    auth.account = { did: post.author.did!, handle: post.author.handle };
    invokeMock.mockResolvedValueOnce(post.id);
    await togglePinPost(post);
    expect(invokeMock).toHaveBeenLastCalledWith("set_pinned_post", {
      uri: post.id,
    });
    expect(actionFor(post).pendingPin).toBe(false);

    profileState.profile = {
      did: post.author.did!,
      handle: post.author.handle,
      pinnedPost: post.id,
      followers: 0,
      follows: 0,
      posts: 1,
    };
    invokeMock.mockResolvedValueOnce(null);
    await togglePinPost(post);
    expect(invokeMock).toHaveBeenLastCalledWith("set_pinned_post", { uri: null });
  });

  it("toggles locally in the browser preview", async () => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");

    await toggleLike(post);
    await toggleBookmark(post);

    expect(actionFor(post).liked).toBe(true);
    expect(actionFor(post).bookmarked).toBe(true);
    expect(invokeMock).not.toHaveBeenCalled();
  });
});
