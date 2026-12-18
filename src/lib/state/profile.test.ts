import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  clearProfile,
  clearProfileSearch,
  loadMoreProfile,
  loadMoreProfileSearch,
  loadProfile,
  loadProfileColumn,
  profileColumnState,
  profileState,
  runProfileSearch,
  setProfileTab,
  toggleFollow,
  toggleFollowColumn,
  updateActivitySubscription,
  updatePostInProfiles,
} from "$lib/state/profile.svelte";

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

  it("searches within the profile and paginates results", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") return Promise.resolve(profile);
      return Promise.resolve({ posts: [wirePost("p1")], cursor: null });
    });
    await loadProfile("did:plc:alice");

    invokeMock.mockResolvedValueOnce({
      posts: [wirePost("s1")],
      cursor: "next",
    });
    await runProfileSearch("hello");

    expect(invokeMock).toHaveBeenLastCalledWith("search_posts", {
      query: "hello",
      cursor: null,
      filters: { author: "did:plc:alice" },
    });
    expect(profileState.searchStatus).toBe("ready");
    expect(profileState.searchSubmitted).toBe("hello");
    expect(profileState.searchPosts.map((post) => post.id)).toEqual(["s1"]);

    invokeMock.mockResolvedValueOnce({
      posts: [wirePost("s1"), wirePost("s2")],
      cursor: null,
    });
    await loadMoreProfileSearch();

    expect(invokeMock).toHaveBeenLastCalledWith("search_posts", {
      query: "hello",
      cursor: "next",
      filters: { author: "did:plc:alice" },
    });
    expect(profileState.searchPosts.map((post) => post.id)).toEqual([
      "s1",
      "s2",
    ]);

    clearProfileSearch();
    expect(profileState.searchSubmitted).toBe("");
    expect(profileState.searchStatus).toBe("idle");
    expect(profileState.searchPosts).toEqual([]);
  });

  it("does not search within the profile for a blank query", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") return Promise.resolve(profile);
      return Promise.resolve({ posts: [], cursor: null });
    });
    await loadProfile("did:plc:alice");
    invokeMock.mockClear();

    await runProfileSearch("   ");

    expect(invokeMock).not.toHaveBeenCalled();
    expect(profileState.searchStatus).toBe("idle");
  });

  it("patches edited posts in loaded profile views", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") return Promise.resolve(profile);
      return Promise.resolve({ posts: [wirePost("p1")], cursor: null });
    });
    await loadProfile("did:plc:alice");

    updatePostInProfiles("p1", {
      cid: "bafyreiedited",
      text: "Edited",
      editedAt: "2026-01-02T00:00:00.000Z",
    });

    expect(profileState.posts[0].text).toBe("Edited");
    expect(profileState.posts[0].cid).toBe("bafyreiedited");
    expect(profileState.posts[0].editedAt).toBe("2026-01-02T00:00:00.000Z");
  });

  it("loads and paginates profile tabs through get_timeline", async () => {
    invokeMock.mockImplementation((command: string, args: unknown) => {
      if (command === "get_profile") return Promise.resolve(profile);
      if (command === "get_author_feed") {
        return Promise.resolve({ posts: [wirePost("p1")], cursor: "a" });
      }
      if (command === "get_timeline") {
        const { cursor } = args as { cursor: string | null };
        return Promise.resolve({
          posts: [wirePost(cursor ? "media-2" : "media-1")],
          cursor: cursor ? null : "media-next",
        });
      }
      return Promise.resolve({ posts: [], cursor: null });
    });

    await loadProfile("did:plc:alice");
    await setProfileTab("media");

    expect(invokeMock).toHaveBeenCalledWith("get_timeline", {
      feed: { kind: "media", actor: "did:plc:alice" },
      cursor: null,
    });
    expect(profileState.tab).toBe("media");
    expect(profileState.tabStatus).toBe("ready");
    expect(profileState.posts.map((post) => post.id)).toEqual(["media-1"]);
    expect(profileState.cursor).toBe("media-next");

    await loadMoreProfile();

    expect(invokeMock).toHaveBeenLastCalledWith("get_timeline", {
      feed: { kind: "media", actor: "did:plc:alice" },
      cursor: "media-next",
    });
    expect(profileState.posts.map((post) => post.id)).toEqual([
      "media-1",
      "media-2",
    ]);
  });

  it("keeps the profile header when a tab fails and retries it", async () => {
    let failOnce = true;
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") return Promise.resolve(profile);
      if (command === "get_author_feed") {
        return Promise.resolve({ posts: [wirePost("p1")], cursor: null });
      }
      if (command === "get_timeline" && failOnce) {
        failOnce = false;
        return Promise.reject(new Error("boom"));
      }
      if (command === "get_timeline") {
        return Promise.resolve({ posts: [wirePost("liked-1")], cursor: null });
      }
      return Promise.resolve({ posts: [], cursor: null });
    });

    await loadProfile("did:plc:alice");
    await setProfileTab("likes");
    expect(profileState.status).toBe("ready");
    expect(profileState.tabStatus).toBe("error");
    expect(profileState.profile?.handle).toBe("alice.test");

    await setProfileTab("likes");
    expect(profileState.tabStatus).toBe("ready");
    expect(profileState.posts[0].id).toBe("liked-1");
  });

  it("updates activity subscription notifications for the profile", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_profile") return Promise.resolve(profile);
      return Promise.resolve({ posts: [], cursor: null });
    });
    await loadProfile("did:plc:alice");

    invokeMock.mockResolvedValueOnce({ post: true, reply: true });
    const ok = await updateActivitySubscription(true, true);

    expect(ok).toBe(true);
    expect(invokeMock).toHaveBeenLastCalledWith("set_activity_subscription", {
      actor: "did:plc:alice",
      post: true,
      reply: true,
    });
    expect(profileState.profile?.activitySubscription).toEqual({
      post: true,
      reply: true,
    });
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

  it("keeps profile columns isolated from the full profile view", async () => {
    invokeMock.mockImplementation(
      (command: string, args?: { actor?: string }) => {
        if (command === "get_profile") {
          const bob = args?.actor === "did:plc:bob";
          return Promise.resolve({
            ...profile,
            did: args?.actor,
            handle: bob ? "bob.test" : "alice.test",
          });
        }
        if (command === "follow_actor") {
          return Promise.resolve("at://did:plc:me/app.bsky.graph.follow/1");
        }
        const post = wirePost(args?.actor === "did:plc:bob" ? "bob-p" : "alice-p");
        return Promise.resolve({ posts: [post], cursor: null });
      },
    );

    await loadProfile("did:plc:alice");
    await loadProfileColumn("profile-1", "did:plc:bob");

    expect(profileState.profile?.handle).toBe("alice.test");
    expect(profileColumnState("profile-1").profile?.handle).toBe("bob.test");
    expect(profileColumnState("profile-1").posts[0].id).toBe("bob-p");

    await toggleFollowColumn("profile-1");
    expect(profileState.profile?.followers).toBe(10);
    expect(profileColumnState("profile-1").profile?.followers).toBe(11);
    expect(profileColumnState("profile-1").profile?.following).toBe(
      "at://did:plc:me/app.bsky.graph.follow/1",
    );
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
