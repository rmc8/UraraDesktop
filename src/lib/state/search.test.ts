import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import { addColumn, deck, initDeck } from "$lib/state/deck.svelte";
import {
  clearSearch,
  removeSearchColumnState,
  runColumnSearch,
  runSearch,
  searchColumnState,
  searchState,
} from "$lib/state/search.svelte";

const wirePost = {
  id: "at://did:plc:alice/app.bsky.feed.post/1",
  author: { did: "did:plc:alice", handle: "alice.test", displayName: "Alice" },
  createdAt: "2026-01-01T00:00:00.000Z",
  text: "Hello",
  stats: { replies: 1, reposts: 2, likes: 3 },
  liked: false,
  reposted: false,
  bookmarked: false,
};

describe("search state", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearSearch();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    clearSearch();
  });

  it("loads posts and actors together for a query", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "search_posts") {
        return Promise.resolve({ posts: [wirePost], cursor: "next-posts" });
      }
      return Promise.resolve({
        actors: [
          { did: "did:plc:alice", handle: "alice.test", displayName: "Alice" },
        ],
        cursor: "next-actors",
      });
    });

    await runSearch("  alice  ");

    expect(searchState.submitted).toBe("alice");
    expect(searchState.status).toBe("ready");
    expect(searchState.posts).toHaveLength(1);
    expect(searchState.posts[0].text).toBe("Hello");
    expect(searchState.actors).toHaveLength(1);
    expect(invokeMock).toHaveBeenCalledWith("search_posts", {
      query: "alice",
      cursor: null,
    });
    expect(invokeMock).toHaveBeenCalledWith("search_actors", {
      query: "alice",
      cursor: null,
    });
  });

  it("returns to idle for blank queries", async () => {
    await runSearch("   ");

    expect(searchState.status).toBe("idle");
    expect(searchState.submitted).toBe("");
    expect(invokeMock).not.toHaveBeenCalled();
  });

  it("passes active filters to search_posts", async () => {
    invokeMock.mockResolvedValue({ posts: [wirePost], actors: [], cursor: null });
    searchState.filters.since = "2026-01-01";
    searchState.filters.lang = "ja";
    searchState.filters.author = "@alice.test";

    await runSearch("hello");

    expect(invokeMock).toHaveBeenCalledWith("search_posts", {
      query: "hello",
      cursor: null,
      filters: {
        since: "2026-01-01",
        lang: "ja",
        author: "alice.test",
      },
    });
  });

  it("discards a stale response when another search starts", async () => {
    let resolveFirst!: (value: unknown) => void;
    invokeMock.mockImplementationOnce(
      () =>
        new Promise((done) => {
          resolveFirst = done;
        }),
    );
    invokeMock.mockResolvedValueOnce({ actors: [], cursor: null });

    const first = runSearch("first");
    invokeMock.mockResolvedValueOnce({ posts: [], cursor: null });
    invokeMock.mockResolvedValueOnce({ actors: [], cursor: null });
    const second = runSearch("second");
    await second;

    resolveFirst({ posts: [wirePost], cursor: null });
    await first;

    expect(searchState.submitted).toBe("second");
    expect(searchState.posts).toEqual([]);
    expect(searchState.status).toBe("ready");
  });

  it("isolates search state per deck column and from the page", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "search_posts") {
        return Promise.resolve({ posts: [wirePost], cursor: null });
      }
      return Promise.resolve({ actors: [], cursor: null });
    });

    await runColumnSearch("column-a", "  alpha  ");
    const first = searchColumnState("column-a");
    expect(first.submitted).toBe("alpha");
    expect(first.status).toBe("ready");
    expect(first.posts).toHaveLength(1);
    expect(searchState.status).toBe("idle");
    expect(searchColumnState("column-b").status).toBe("idle");

    await runColumnSearch("column-b", "beta");
    const second = searchColumnState("column-b");
    expect(second.submitted).toBe("beta");
    expect(first.submitted).toBe("alpha");
    expect(searchState.submitted).toBe("");

    first.query = "gamma";
    await runColumnSearch("column-a");
    expect(first.submitted).toBe("gamma");
    expect(second.submitted).toBe("beta");
  });

  it("clears page and column search state together", async () => {
    invokeMock.mockResolvedValue({ posts: [wirePost], actors: [], cursor: null });
    await runColumnSearch("column-a", "alpha");
    await runSearch("page");

    clearSearch();

    expect(searchState.status).toBe("idle");
    expect(searchState.submitted).toBe("");
    expect(searchColumnState("column-a").status).toBe("idle");
    expect(searchColumnState("column-a").query).toBe("");
    expect(searchColumnState("column-a").posts).toEqual([]);
  });

  it("saves the query as the search column title", async () => {
    localStorage.clear();
    initDeck();
    const id = addColumn("search")!;
    invokeMock.mockResolvedValue({ posts: [wirePost], actors: [], cursor: null });

    await runColumnSearch(id, "  alpha  ");

    expect(deck.columns.find((column) => column.id === id)?.title).toBe(
      "alpha",
    );
  });

  it("drops a removed column's search state", async () => {
    invokeMock.mockResolvedValue({ posts: [wirePost], actors: [], cursor: null });
    await runColumnSearch("column-a", "alpha");
    expect(searchColumnState("column-a").status).toBe("ready");

    removeSearchColumnState("column-a");

    expect(searchColumnState("column-a").status).toBe("idle");
    expect(searchColumnState("column-a").submitted).toBe("");
  });
});
