import { describe, expect, it } from "vitest";
import { postWebUrl, type PostFacet } from "$lib/domain/post";
import { splitRichText } from "$lib/domain/richText";

describe("splitRichText", () => {
  it("returns plain text without facets", () => {
    expect(splitRichText("Hello", null)).toEqual([{ text: "Hello" }]);
  });

  it("splits links, mentions, and tags", () => {
    const facets: PostFacet[] = [
      { kind: "link", start: 17, end: 36, uri: "https://example.com" },
      { kind: "mention", start: 6, end: 12, did: "did:plc:alice" },
      { kind: "tag", start: 13, end: 16, tag: "青空" },
    ];
    const segments = splitRichText("こんにちは @alice #青空 https://example.com", facets);

    expect(segments.map((segment) => [segment.text, segment.facet?.kind])).toEqual([
      ["こんにちは ", undefined],
      ["@alice", "mention"],
      [" ", undefined],
      ["#青空", "tag"],
      [" ", undefined],
      ["https://example.com", "link"],
    ]);
  });

  it("clamps overlapping and out-of-range facets", () => {
    const facets: PostFacet[] = [
      { kind: "mention", start: 0, end: 5, did: "did:plc:a" },
      { kind: "tag", start: 3, end: 99, tag: "a" },
      { kind: "tag", start: -4, end: 2, tag: "ignored" },
    ];

    expect(splitRichText("abc", facets)).toEqual([
      { text: "abc", facet: facets[0] },
    ]);
  });
});

describe("postWebUrl", () => {
  it("builds the web URL from the handle and record key", () => {
    expect(
      postWebUrl({
        id: "at://did:plc:alice/app.bsky.feed.post/3abc",
        author: { handle: "alice.test" },
      }),
    ).toBe("https://bsky.app/profile/alice.test/post/3abc");
  });
});
