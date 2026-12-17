import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/auth.svelte";
import {
  clearProfile,
  loadMoreProfile,
  loadProfile,
  profileState,
  toggleFollow,
} from "$lib/profile.svelte";

const standardSiteArticle = {
  uri: "at://did:plc:alice/site.standard.document/entry1",
  title: "A longform article",
  url: "https://blog.example.com/posts/one",
  siteUri: "at://did:plc:alice/site.standard.publication/main",
  siteName: "Alice's Blog",
  description: "Summary",
  publishedAt: "2026-02-03T00:00:00.000Z",
};

const profile = {
  did: "did:plc:alice",
  handle: "alice.test",
  displayName: "Alice",
  followers: 10,
  follows: 20,
  posts: 30,
};

function wirePost(id: string) {
  return {
    id,
    author: { did: "did:plc:alice", handle: "alice.test", displayName: "Alice" },
    createdAt: "2026-01-01T00:00:00.000Z",
    text: "Post",
    stats: { replies: 0, reposts: 0, likes: 0 },
    liked: false,
    reposted: false,
    bookmarked: false,
  };
}

describe("profile state", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearProfile();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    clearProfile();
  });

  it("loads the profile header and first page together", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") return Promise.resolve(profile);
      return Promise.resolve({
        posts: [wirePost("p1")],
        cursor: "next",
      });
    });

    await loadProfile("did:plc:alice");

    expect(profileState.status).toBe("ready");
    expect(profileState.profile?.handle).toBe("alice.test");
    expect(profileState.posts).toHaveLength(1);
    expect(profileState.cursor).toBe("next");
  });

  it("loads Standard.site articles with the profile", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") return Promise.resolve(profile);
      if (command === "list_standard_site_articles") {
        return Promise.resolve([standardSiteArticle]);
      }
      return Promise.resolve({ posts: [wirePost("p1")], cursor: null });
    });

    await loadProfile("did:plc:alice");

    expect(profileState.standardSite).toEqual([standardSiteArticle]);
  });

  it("keeps loading the profile when the Standard.site lookup fails", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") return Promise.resolve(profile);
      if (command === "list_standard_site_articles") {
        return Promise.reject(new Error("unavailable"));
      }
      return Promise.resolve({ posts: [wirePost("p1")], cursor: null });
    });

    await loadProfile("did:plc:alice");

    expect(profileState.status).toBe("ready");
    expect(profileState.standardSite).toEqual([]);
  });

  it("appends paginated posts without duplicates", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") return Promise.resolve(profile);
      return Promise.resolve({ posts: [wirePost("p1")], cursor: "next" });
    });
    await loadProfile("did:plc:alice");

    invokeMock.mockResolvedValueOnce({
      posts: [wirePost("p1"), wirePost("p2")],
      cursor: null,
    });
    await loadMoreProfile();

    expect(profileState.posts.map((post) => post.id)).toEqual(["p1", "p2"]);
    expect(profileState.cursor).toBeNull();
  });

  it("toggles follow and keeps the follower count in step", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") return Promise.resolve(profile);
      return Promise.resolve({ posts: [], cursor: null });
    });
    await loadProfile("did:plc:alice");

    invokeMock.mockResolvedValueOnce(
      "at://did:plc:me/app.bsky.graph.follow/1",
    );
    await toggleFollow();
    expect(invokeMock).toHaveBeenCalledWith("follow_actor", {
      did: "did:plc:alice",
    });
    expect(profileState.profile?.following).toBe(
      "at://did:plc:me/app.bsky.graph.follow/1",
    );
    expect(profileState.profile?.followers).toBe(11);

    invokeMock.mockResolvedValueOnce(undefined);
    await toggleFollow();
    expect(invokeMock).toHaveBeenCalledWith("unfollow_actor", {
      uri: "at://did:plc:me/app.bsky.graph.follow/1",
    });
    expect(profileState.profile?.following).toBeNull();
    expect(profileState.profile?.followers).toBe(10);
  });

  it("keeps the previous follow state when the request fails", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") return Promise.resolve(profile);
      return Promise.resolve({ posts: [], cursor: null });
    });
    await loadProfile("did:plc:alice");

    invokeMock.mockRejectedValueOnce({ code: "follow", detail: "boom" });
    await toggleFollow();
    expect(profileState.profile?.following).toBeUndefined();
    expect(profileState.profile?.followers).toBe(10);
    expect(profileState.followError?.code).toBe("follow");
  });

  it("ignores a stale profile when the actor changes", async () => {
    let resolveProfile!: (value: unknown) => void;
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") {
        return new Promise((done) => {
          resolveProfile = done;
        });
      }
      return Promise.resolve({ posts: [], cursor: null });
    });

    const pending = loadProfile("did:plc:alice");
    profileState.actor = "did:plc:bob";
    resolveProfile(profile);
    await pending;

    expect(profileState.status).toBe("loading");
    expect(profileState.profile).toBeNull();
  });
});
