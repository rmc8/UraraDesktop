import { describe, expect, it } from "vitest";
import { mapWirePost } from "$lib/domain/feedWire";

describe("mapWirePost", () => {
  it("maps quoted authors and nested media", () => {
    const post = mapWirePost({
      id: "at://did:plc:alice/app.bsky.feed.post/1",
      author: { did: "did:plc:alice", handle: "alice.test" },
      createdAt: "2026-01-01T00:00:00.000Z",
      text: "Look",
      via: "Urara",
      facets: [{ kind: "tag", start: 0, end: 4, tag: "Look" }],
      embed: {
        kind: "record",
        record: {
          uri: "at://did:plc:bob/app.bsky.feed.post/q1",
          author: {
            did: "did:plc:bob",
            handle: "bob.test",
            displayName: "Bob",
          },
          text: "Quoted",
          media: {
            kind: "images",
            images: [
              {
                url: "https://cdn.example/q.jpg",
                alt: "Quoted photo",
                width: 4,
                height: 3,
              },
            ],
          },
        },
      },
      stats: { replies: 0, reposts: 0, likes: 1 },
      liked: false,
      reposted: false,
      bookmarked: false,
    });

    expect(post.via).toBe("Urara");
    expect(post.facets).toEqual([
      { kind: "tag", start: 0, end: 4, tag: "Look" },
    ]);
    expect(post.embed?.kind).toBe("record");
    if (post.embed?.kind !== "record") return;
    expect(post.embed.record?.author.name).toBe("Bob");
    expect(post.embed.record?.author.handle).toBe("bob.test");
    expect(post.embed.record?.author.initial).toBe("B");
    expect(post.embed.record?.media?.kind).toBe("images");
  });

  it("maps reply and repost flags", () => {
    const base = {
      id: "at://did:plc:alice/app.bsky.feed.post/1",
      author: { did: "did:plc:alice", handle: "alice.test" },
      createdAt: "2026-01-01T00:00:00.000Z",
      text: "Hello",
      stats: { replies: 0, reposts: 0, likes: 0 },
      liked: false,
      reposted: false,
      bookmarked: false,
    };
    const reply = mapWirePost({
      ...base,
      isReply: true,
      replyParentDid: "did:plc:bob",
      replyParentHandle: "bob.test",
    });
    const repost = mapWirePost({
      ...base,
      isRepost: true,
      repostedByDid: "did:plc:bob",
      repostedBy: "bob.test",
      repostedByName: "Bob",
    });

    expect(reply.isReply).toBe(true);
    expect(reply.isRepost).toBeUndefined();
    expect(reply.replyParentHandle).toBe("bob.test");
    expect(repost.isRepost).toBe(true);
    expect(repost.isReply).toBeUndefined();
    expect(repost.repostedByDid).toBe("did:plc:bob");
    expect(repost.repostedByName).toBe("Bob");
  });
});
