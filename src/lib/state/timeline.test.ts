import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import { addColumn, deck, initDeck, updateColumnSettings } from "$lib/state/deck.svelte";
import { serializeFeedEntry } from "$lib/domain/feedCache";
import { mapWirePost } from "$lib/domain/feedWire";
import {
  clearTimeline,
  applyPendingColumn,
  hydrateCachedTimelines,
  insertOptimisticPost,
  loadColumnTimeline,
  loadTimeline,
  refreshColumnTimeline,
  refreshDueColumns,
  refreshSingleTimelines,
  refreshTimeline,
  removePostFromBookmarks,
  ingestTimelinePosts,
  setTimelineCacheAccount,
  syncDeckColumns,
  timelineFor,
  timelineForColumn,
} from "$lib/state/timeline.svelte";

function wirePage(text: string) {
  return {
    posts: [
      {
        id: `at://did:plc:alice/app.bsky.feed.post/${text}`,
        author: {
          did: "did:plc:alice",
          handle: "alice.test",
          displayName: "Alice",
        },
        createdAt: "2026-01-01T00:00:00.000Z",
        text,
        stats: { replies: 0, reposts: 0, likes: 1 },
        liked: false,
        reposted: false,
        bookmarked: false,
      },
    ],
    cursor: null,
  };
}

describe("timeline loading", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    localStorage.clear();
    initDeck();
    clearTimeline();
    syncDeckColumns(deck.columns);
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    setTimelineCacheAccount(null);
    clearTimeline();
  });

  it("restarts loading when the account selection changes", async () => {
    let resolveFirst!: (value: unknown) => void;
    invokeMock
      .mockImplementationOnce(
        () =>
          new Promise((done) => {
            resolveFirst = done;
          }),
      )
      .mockResolvedValueOnce(wirePage("second"));

    const first = loadTimeline("following");
    expect(timelineFor("following").status).toBe("loading");

    auth.selection = 2;
    await loadTimeline("following");
    expect(timelineFor("following").status).toBe("ready");
    expect(timelineFor("following").posts[0].text).toBe("second");

    resolveFirst(wirePage("first"));
    await first;
    expect(timelineFor("following").status).toBe("ready");
    expect(timelineFor("following").posts[0].text).toBe("second");
  });

  it("clears timelines in place so column state references stay reactive", async () => {
    invokeMock.mockResolvedValue(wirePage("first"));
    await loadColumnTimeline("following");
    const state = timelineForColumn("following");
    expect(state.status).toBe("ready");
    expect(state.posts).toHaveLength(1);

    clearTimeline();

    expect(timelineForColumn("following")).toBe(state);
    expect(state.status).toBe("idle");
    expect(state.posts).toEqual([]);
  });

  it("delivers stream posts only to realtime following columns", async () => {
    invokeMock.mockResolvedValue(wirePage("old"));
    await loadTimeline("following");
    await loadColumnTimeline("following");
    await loadColumnTimeline("discover");

    updateColumnSettings("following", { autoRefreshSeconds: -1 });
    syncDeckColumns(deck.columns);

    ingestTimelinePosts("following", [wirePage("live").posts[0]]);

    expect(timelineFor("following").pending.map((post) => post.text)).toEqual([
      "live",
    ]);
    expect(
      timelineForColumn("following").pending.map((post) => post.text),
    ).toEqual(["live"]);
    expect(timelineForColumn("discover").pending).toEqual([]);
  });

  it("does not stream into following columns with polling refresh", async () => {
    invokeMock.mockResolvedValue(wirePage("old"));
    await loadColumnTimeline("following");

    ingestTimelinePosts("following", [wirePage("live").posts[0]]);

    expect(timelineForColumn("following").pending).toEqual([]);
  });

  it("drops duplicate posts from a page before rendering keyed lists", async () => {
    invokeMock.mockResolvedValue({
      posts: [
        wirePage("dup").posts[0],
        wirePage("dup").posts[0],
        wirePage("other").posts[0],
      ],
      cursor: null,
    });

    await loadColumnTimeline("following");

    expect(timelineForColumn("following").posts.map((post) => post.text)).toEqual([
      "dup",
      "other",
    ]);
  });

  it("shows a published post immediately and replaces it with the server copy", async () => {
    invokeMock
      .mockResolvedValueOnce(wirePage("old"))
      .mockResolvedValueOnce(wirePage("mine"));
    await loadTimeline("following");

    const optimistic = {
      id: "at://did:plc:alice/app.bsky.feed.post/mine",
      cid: "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
      author: {
        did: "did:plc:alice",
        name: "Alice",
        handle: "alice.test",
        initial: "A",
        tone: "teal" as const,
      },
      createdAt: "2026-01-02T00:00:00.000Z",
      text: "mine",
      stats: { replies: 0, reposts: 0, likes: 0 },
      optimistic: true,
    };
    insertOptimisticPost(optimistic);
    expect(timelineFor("following").posts.map((post) => post.text)).toEqual([
      "mine",
      "old",
    ]);

    await refreshTimeline("following");
    const state = timelineFor("following");
    expect(state.posts.map((post) => post.text)).toEqual(["mine", "old"]);
    expect(state.posts[0].optimistic).toBeUndefined();
    expect(state.posts[0].stats.likes).toBe(1);
    expect(state.pending).toEqual([]);
  });

  it("creates the slot lazily when loading a deck column", async () => {
    invokeMock.mockResolvedValue(wirePage("bookmarked"));

    expect(timelineForColumn("bookmarks").status).toBe("idle");
    await loadColumnTimeline("bookmarks");

    expect(timelineForColumn("bookmarks").status).toBe("ready");
    expect(timelineForColumn("bookmarks").posts[0].text).toBe("bookmarked");

    const bookmarked = timelineForColumn("bookmarks").posts[0];
    removePostFromBookmarks(bookmarked.id);
    expect(timelineForColumn("bookmarks").posts).toHaveLength(0);
  });

  it("loads likes, author, and list deck columns with their feed params", async () => {
    invokeMock.mockResolvedValue(wirePage("ok"));

    const likesId = addColumn("likes")!;
    syncDeckColumns(deck.columns);
    await loadColumnTimeline(likesId);
    expect(invokeMock).toHaveBeenCalledWith("get_timeline", {
      feed: { kind: "likes" },
      cursor: null,
    });

    const mediaId = addColumn("media")!;
    syncDeckColumns(deck.columns);
    await loadColumnTimeline(mediaId);
    expect(invokeMock).toHaveBeenCalledWith("get_timeline", {
      feed: { kind: "media" },
      cursor: null,
    });

    const repliesId = addColumn("replies")!;
    syncDeckColumns(deck.columns);
    await loadColumnTimeline(repliesId);
    expect(invokeMock).toHaveBeenCalledWith("get_timeline", {
      feed: { kind: "replies" },
      cursor: null,
    });

    const repostsId = addColumn("reposts")!;
    syncDeckColumns(deck.columns);
    await loadColumnTimeline(repostsId);
    expect(invokeMock).toHaveBeenCalledWith("get_timeline", {
      feed: { kind: "reposts" },
      cursor: null,
    });

    const authorId = addColumn("author", "did:plc:alice", "My posts")!;
    syncDeckColumns(deck.columns);
    await loadColumnTimeline(authorId);
    expect(invokeMock).toHaveBeenCalledWith("get_timeline", {
      feed: { kind: "author", actor: "did:plc:alice" },
      cursor: null,
    });

    const listUri = "at://did:plc:alice/app.bsky.graph.list/1";
    const listId = addColumn("list", listUri, "Friends")!;
    syncDeckColumns(deck.columns);
    await loadColumnTimeline(listId);
    expect(invokeMock).toHaveBeenCalledWith("get_timeline", {
      feed: { kind: "list", uri: listUri },
      cursor: null,
    });

    const authorMediaId = addColumn("author-media", "alice.test")!;
    syncDeckColumns(deck.columns);
    await loadColumnTimeline(authorMediaId);
    expect(invokeMock).toHaveBeenCalledWith("get_timeline", {
      feed: { kind: "media", actor: "alice.test" },
      cursor: null,
    });

    const authorRepliesId = addColumn("author-replies", "alice.test")!;
    syncDeckColumns(deck.columns);
    await loadColumnTimeline(authorRepliesId);
    expect(invokeMock).toHaveBeenCalledWith("get_timeline", {
      feed: { kind: "replies", actor: "alice.test" },
      cursor: null,
    });

    const authorRepostsId = addColumn("author-reposts", "alice.test")!;
    syncDeckColumns(deck.columns);
    await loadColumnTimeline(authorRepostsId);
    expect(invokeMock).toHaveBeenCalledWith("get_timeline", {
      feed: { kind: "reposts", actor: "alice.test" },
      cursor: null,
    });

    const authorLikesId = addColumn("author-likes", "alice.test")!;
    syncDeckColumns(deck.columns);
    await loadColumnTimeline(authorLikesId);
    expect(invokeMock).toHaveBeenCalledWith("get_timeline", {
      feed: { kind: "likes", actor: "alice.test" },
      cursor: null,
    });
  });

  it("skips refreshes when layouts switch shortly after loading", async () => {
    invokeMock.mockResolvedValue(wirePage("first"));
    await loadTimeline("following");
    await loadColumnTimeline("following");
    invokeMock.mockClear();

    refreshSingleTimelines();
    refreshDueColumns();
    await Promise.resolve();

    expect(invokeMock).not.toHaveBeenCalled();
  });

  it("buffers refreshed posts until the pending chip is applied", async () => {
    invokeMock
      .mockResolvedValueOnce(wirePage("old"))
      .mockResolvedValueOnce(wirePage("new"));

    await loadColumnTimeline("bookmarks");
    await refreshColumnTimeline("bookmarks");

    const state = timelineForColumn("bookmarks");
    expect(state.posts.map((post) => post.text)).toEqual(["old"]);
    expect(state.pending.map((post) => post.text)).toEqual(["new"]);

    applyPendingColumn("bookmarks");
    expect(state.posts.map((post) => post.text)).toEqual(["new", "old"]);
    expect(state.pending).toEqual([]);
  });

  it("ignores column ids that are not feed columns", async () => {
    await loadColumnTimeline("not-a-column");
    expect(invokeMock).not.toHaveBeenCalled();
  });

  it("hydrates cached feeds before the network responds", async () => {
    const cachedPost = mapWirePost(wirePage("cached").posts[0]);
    localStorage.setItem(
      "urara-desktop.feed-cache.did:plc:me.feed:following",
      serializeFeedEntry([cachedPost], "cached-cursor"),
    );
    setTimelineCacheAccount("did:plc:me");
    hydrateCachedTimelines();

    const state = timelineFor("following");
    expect(state.status).toBe("ready");
    expect(state.posts[0]?.text).toBe("cached");
    expect(state.cursor).toBe("cached-cursor");

    invokeMock.mockResolvedValueOnce(wirePage("fresh"));
    await loadTimeline("following");
    expect(state.status).toBe("ready");
    expect(state.posts.map((post) => post.text)).toEqual(["fresh"]);
  });
});
