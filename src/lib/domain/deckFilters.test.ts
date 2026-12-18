import { describe, expect, it } from "vitest";
import { filterColumnPosts, postHashPercent } from "$lib/domain/deckFilters";
import type { TimelinePost } from "$lib/domain/post";

function post(overrides: Partial<TimelinePost> = {}): TimelinePost {
  return {
    id: "at://did:plc:alice/app.bsky.feed.post/1",
    author: {
      did: "did:plc:alice",
      name: "Alice",
      handle: "alice.test",
      initial: "A",
      tone: "teal",
    },
    createdAt: "2026-01-01T00:00:00.000Z",
    text: "hello",
    stats: { replies: 0, reposts: 0, likes: 0 },
    ...overrides,
  };
}

describe("filterColumnPosts", () => {
  it("filters reposts by volume level", () => {
    const repost = post({ id: "at://did:plc:bob/app.bsky.feed.post/r", isRepost: true });
    const original = post({ id: "at://did:plc:bob/app.bsky.feed.post/o" });

    expect(
      filterColumnPosts([repost, original], { hideRepost: "all" }, "did:plc:me"),
    ).toHaveLength(2);
    expect(
      filterColumnPosts([repost, original], { hideRepost: "none" }, "did:plc:me"),
    ).toEqual([original]);
    expect(
      filterColumnPosts([repost, original], { hideReposts: true }, "did:plc:me"),
    ).toEqual([original]);
  });

  it("applies deterministic partial repost filtering", () => {
    const reposts = Array.from({ length: 40 }, (_, index) =>
      post({
        id: `at://did:plc:bob/app.bsky.feed.post/${index}`,
        isRepost: true,
      }),
    );
    const first = filterColumnPosts(reposts, { hideRepost: "soso" }, "did:plc:me");
    const second = filterColumnPosts(reposts, { hideRepost: "soso" }, "did:plc:me");

    expect(first.map((item) => item.id)).toEqual(second.map((item) => item.id));
    expect(first.length).toBeGreaterThan(0);
    expect(first.length).toBeLessThan(reposts.length);
    expect(
      first.every(
        (item) => postHashPercent(item.id) >= 50 && postHashPercent(item.id) < 100,
      ),
    ).toBe(true);
  });

  it("filters replies by parent author relationship", () => {
    const replyToOther = post({
      id: "at://did:plc:alice/app.bsky.feed.post/1",
      isReply: true,
      replyParentDid: "did:plc:bob",
      replyParentFollowing: false,
    });
    const replyToFollowed = post({
      id: "at://did:plc:alice/app.bsky.feed.post/2",
      isReply: true,
      replyParentDid: "did:plc:carol",
      replyParentFollowing: true,
    });
    const replyToMe = post({
      id: "at://did:plc:alice/app.bsky.feed.post/3",
      isReply: true,
      replyParentDid: "did:plc:me",
    });
    const all = [replyToOther, replyToFollowed, replyToMe];

    expect(
      filterColumnPosts(all, { hideReply: "all" }, "did:plc:me"),
    ).toHaveLength(3);
    expect(
      filterColumnPosts(all, { hideReply: "following" }, "did:plc:me").map(
        (item) => item.id,
      ),
    ).toEqual([replyToFollowed.id, replyToMe.id]);
    expect(
      filterColumnPosts(all, { hideReply: "me" }, "did:plc:me").map(
        (item) => item.id,
      ),
    ).toEqual([replyToMe.id]);
  });

  it("keeps reposted replies when showRepostedReply is enabled", () => {
    const repostedReply = post({
      id: "at://did:plc:alice/app.bsky.feed.post/1",
      isReply: true,
      isRepost: true,
      replyParentDid: "did:plc:bob",
    });

    expect(
      filterColumnPosts([repostedReply], { hideReply: "me" }, "did:plc:me"),
    ).toEqual([]);
    expect(
      filterColumnPosts(
        [repostedReply],
        { hideReply: "me", showRepostedReply: true },
        "did:plc:me",
      ),
    ).toEqual([repostedReply]);
  });

  it("hides quote posts when enabled", () => {
    const quote = post({
      id: "at://did:plc:alice/app.bsky.feed.post/1",
      embed: { kind: "record", record: null },
    });
    const quoteWithMedia = post({
      id: "at://did:plc:alice/app.bsky.feed.post/2",
      embed: {
        kind: "recordWithMedia",
        record: null,
        media: { kind: "images", images: [] },
      },
    });
    const plain = post({ id: "at://did:plc:alice/app.bsky.feed.post/3" });

    expect(
      filterColumnPosts([quote, quoteWithMedia, plain], { hideQuote: true }, "did:plc:me"),
    ).toEqual([plain]);
  });

  it("applies language filtering only when enabled", () => {
    const japanese = post({
      id: "at://did:plc:alice/app.bsky.feed.post/1",
      langs: ["ja"],
    });
    const english = post({
      id: "at://did:plc:alice/app.bsky.feed.post/2",
      langs: ["en"],
    });

    expect(
      filterColumnPosts(
        [japanese, english],
        { languageFilter: "ja", languageFilterEnabled: true },
        "did:plc:me",
      ),
    ).toEqual([japanese]);
    expect(
      filterColumnPosts(
        [japanese, english],
        { languageFilter: "ja", languageFilterEnabled: false },
        "did:plc:me",
      ),
    ).toHaveLength(2);
  });
});
