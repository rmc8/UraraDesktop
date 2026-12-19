import { describe, expect, it } from "vitest";
import {
  filterUnfollowedReplies,
  isReplyToUnfollowed,
} from "$lib/domain/replyFilter";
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

describe("isReplyToUnfollowed", () => {
  it("matches replies to accounts the viewer does not follow", () => {
    const reply = post({
      isReply: true,
      replyParentDid: "did:plc:bob",
      replyParentFollowing: false,
    });

    expect(isReplyToUnfollowed(reply, "did:plc:me")).toBe(true);
  });

  it("keeps replies to followed accounts", () => {
    const reply = post({
      isReply: true,
      replyParentDid: "did:plc:bob",
      replyParentFollowing: true,
    });

    expect(isReplyToUnfollowed(reply, "did:plc:me")).toBe(false);
  });

  it("keeps replies to the viewer", () => {
    const reply = post({
      isReply: true,
      replyParentDid: "did:plc:me",
      replyParentFollowing: false,
    });

    expect(isReplyToUnfollowed(reply, "did:plc:me")).toBe(false);
  });

  it("keeps the viewer's own replies", () => {
    const reply = post({
      isReply: true,
      replyParentDid: "did:plc:bob",
      replyParentFollowing: false,
    });
    reply.author.did = "did:plc:me";

    expect(isReplyToUnfollowed(reply, "did:plc:me")).toBe(false);
  });

  it("keeps posts without reply parent context", () => {
    expect(
      isReplyToUnfollowed(post({ isReply: true }), "did:plc:me"),
    ).toBe(false);
    expect(
      isReplyToUnfollowed(
        post({ isReply: true, replyParentDid: "did:plc:bob" }),
        null,
      ),
    ).toBe(false);
  });
});

describe("filterUnfollowedReplies", () => {
  const strangerReply = post({
    id: "at://did:plc:alice/app.bsky.feed.post/1",
    isReply: true,
    replyParentDid: "did:plc:bob",
    replyParentFollowing: false,
  });
  const followedReply = post({
    id: "at://did:plc:alice/app.bsky.feed.post/2",
    isReply: true,
    replyParentDid: "did:plc:carol",
    replyParentFollowing: true,
  });
  const plain = post({
    id: "at://did:plc:alice/app.bsky.feed.post/3",
  });

  it("hides replies to unfollowed accounts when enabled", () => {
    expect(
      filterUnfollowedReplies(
        [strangerReply, followedReply, plain],
        "did:plc:me",
        true,
      ).map((item) => item.id),
    ).toEqual([followedReply.id, plain.id]);
  });

  it("keeps everything when disabled", () => {
    expect(
      filterUnfollowedReplies(
        [strangerReply, followedReply, plain],
        "did:plc:me",
        false,
      ),
    ).toEqual([strangerReply, followedReply, plain]);
  });
});
