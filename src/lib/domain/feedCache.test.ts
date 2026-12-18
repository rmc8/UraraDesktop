import { describe, expect, it } from "vitest";
import {
  FEED_CACHE_MAX_AGE_MS,
  parseFeedEntry,
  serializeFeedEntry,
} from "$lib/domain/feedCache";
import type { TimelinePost } from "$lib/domain/post";

const post: TimelinePost = {
  id: "at://did:plc:alice/app.bsky.feed.post/1",
  cid: "bafy",
  author: {
    did: "did:plc:alice",
    name: "Alice",
    handle: "alice.test",
    initial: "A",
    tone: "teal",
  },
  createdAt: "2026-01-01T00:00:00.000Z",
  text: "Hello",
  stats: { replies: 0, reposts: 0, likes: 1 },
};

describe("feed cache helpers", () => {
  it("round-trips the first page and drops optimistic posts", () => {
    const raw = serializeFeedEntry(
      [post, { ...post, id: "optimistic", optimistic: true }],
      "cursor-1",
      1000,
    );
    expect(parseFeedEntry(raw, 1000)).toEqual({
      posts: [post],
      cursor: "cursor-1",
      savedAt: 1000,
    });
  });

  it("rejects malformed and expired entries", () => {
    expect(parseFeedEntry(null)).toBeNull();
    expect(parseFeedEntry("not json")).toBeNull();
    expect(parseFeedEntry('{"posts":[]}')).toBeNull();
    const expired = serializeFeedEntry([post], null, 1000);
    expect(parseFeedEntry(expired, 1000 + FEED_CACHE_MAX_AGE_MS + 1)).toBeNull();
  });

  it("filters invalid posts from a cached entry", () => {
    const raw = JSON.stringify({
      posts: [post, { id: "broken" }],
      cursor: null,
      savedAt: 1000,
    });
    expect(parseFeedEntry(raw, 1000)?.posts).toEqual([post]);
  });
});
