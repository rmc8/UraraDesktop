import { describe, expect, it } from "vitest";
import { passesQuickFilters } from "$lib/domain/quickFilter";
import type { TimelinePost } from "$lib/domain/post";

function post(overrides: Partial<TimelinePost> = {}): TimelinePost {
  return {
    id: "at://did:plc:a/app.bsky.feed.post/1",
    author: {
      did: "did:plc:a",
      name: "Alice",
      handle: "alice.test",
      initial: "A",
      tone: "teal",
    },
    createdAt: "2026-01-01T00:00:00Z",
    text: "Hello",
    stats: { replies: 0, reposts: 0, likes: 0 },
    ...overrides,
  };
}

describe("quick filters", () => {
  it("filters media-only posts including recordWithMedia", () => {
    expect(passesQuickFilters(post(), ["media"])).toBe(false);
    expect(
      passesQuickFilters(
        post({ embed: { kind: "images", images: [] } }),
        ["media"],
      ),
    ).toBe(true);
    expect(
      passesQuickFilters(
        post({
          embed: {
            kind: "recordWithMedia",
            record: null,
            media: { kind: "video", playlist: "https://example.com/v.m3u8" },
          },
        }),
        ["media"],
      ),
    ).toBe(true);
  });

  it("hides reposts and replies", () => {
    expect(passesQuickFilters(post({ isRepost: true }), ["hideReposts"])).toBe(
      false,
    );
    expect(passesQuickFilters(post({ isReply: true }), ["hideReplies"])).toBe(
      false,
    );
    expect(passesQuickFilters(post({ isReply: true }), [])).toBe(true);
  });

  it("detects Japanese posts from langs or text", () => {
    expect(passesQuickFilters(post({ langs: ["ja"] }), ["japanese"])).toBe(
      true,
    );
    expect(passesQuickFilters(post({ langs: ["en"] }), ["japanese"])).toBe(
      false,
    );
    expect(passesQuickFilters(post({ text: "こんにちは" }), ["japanese"])).toBe(
      true,
    );
    expect(passesQuickFilters(post({ text: "Hello" }), ["japanese"])).toBe(
      false,
    );
  });
});
