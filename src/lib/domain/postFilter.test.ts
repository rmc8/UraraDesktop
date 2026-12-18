import { describe, expect, it } from "vitest";
import {
  contentWarningLabel,
  filterModeratedPosts,
  isFromModeratedActor,
  isPostHidden,
  isRepostMuted,
  matchesLocalKeyword,
  matchesLocalRegex,
  matchesMutedWord,
  passesContentLanguages,
} from "$lib/domain/postFilter";
import type { TimelinePost } from "$lib/domain/post";

function makePost(overrides: Partial<TimelinePost> = {}): TimelinePost {
  return {
    id: "at://did:plc:a/app.bsky.feed.post/1",
    author: {
      did: "did:plc:a",
      name: "Alice",
      handle: "alice.test",
      initial: "A",
      tone: "teal",
    },
    createdAt: "2026-01-01T00:00:00.000Z",
    text: "Hello world",
    stats: { replies: 0, reposts: 0, likes: 0 },
    ...overrides,
  };
}

describe("matchesMutedWord", () => {
  it("matches content words case-insensitively", () => {
    const post = makePost({ text: "Spoilers ahead" });
    expect(
      matchesMutedWord(post, [
        { id: "1", value: "spoiler", targets: ["content"] },
      ]),
    ).toBe(true);
    expect(
      matchesMutedWord(post, [
        { id: "1", value: "baseball", targets: ["content"] },
      ]),
    ).toBe(false);
  });

  it("matches tag targets against hashtag facets", () => {
    const post = makePost({
      text: "Check this #Spoiler",
      facets: [{ kind: "tag", start: 11, end: 19, tag: "spoiler" }],
    });
    expect(
      matchesMutedWord(post, [{ id: "1", value: "spoiler", targets: ["tag"] }]),
    ).toBe(true);
  });

  it("checks quoted post text", () => {
    const post = makePost({
      text: "Look at this",
      embed: {
        kind: "record",
        record: {
          uri: "at://did:plc:b/app.bsky.feed.post/2",
          author: {
            did: "did:plc:b",
            name: "Bob",
            handle: "bob.test",
            initial: "B",
            tone: "amber",
          },
          text: "spoiler inside quote",
        },
      },
    });
    expect(
      matchesMutedWord(post, [
        { id: "1", value: "spoiler", targets: ["content"] },
      ]),
    ).toBe(true);
  });
});

describe("label visibility", () => {
  const settings = {
    adultContentEnabled: true,
    labels: [
      { label: "nudity", visibility: "hide" },
      { label: "spam", visibility: "warn" },
    ],
  };

  it("hides posts with hide labels", () => {
    expect(
      isPostHidden(makePost({ labels: ["nudity"] }), {
        contentSettings: settings,
      }),
    ).toBe(true);
  });

  it("warns on warn labels", () => {
    expect(
      contentWarningLabel(makePost({ labels: ["spam"] }), settings),
    ).toBe("spam");
    expect(
      isPostHidden(makePost({ labels: ["spam"] }), {
        contentSettings: settings,
      }),
    ).toBe(false);
  });

  it("hides explicitly hidden posts and muted posts", () => {
    const post = makePost({ text: "spoiler" });
    expect(
      isPostHidden(post, {
        hiddenPosts: [post.id],
        mutedWords: [{ id: "1", value: "spoiler", targets: ["content"] }],
      }),
    ).toBe(true);
  });

  it("hides posts matching local keyword rules and regexes", () => {
    const post = makePost({ text: "Spoilers inside" });
    expect(matchesLocalKeyword(post, [" spoilers "])).toBe(true);
    expect(matchesLocalKeyword(post, [""])).toBe(false);
    expect(matchesLocalKeyword(post, ["baseball"])).toBe(false);
    expect(
      isPostHidden(post, { localMutedKeywords: ["spoilers"] }),
    ).toBe(true);
    expect(matchesLocalRegex(post, ["^spoilers\\s+ins"])).toBe(true);
    expect(matchesLocalRegex(post, ["["])).toBe(false);
    expect(isPostHidden(post, { localMutedRegexes: ["spoilers\\s+"] })).toBe(
      true,
    );
  });

  it("hides posts from muted and blocked authors and reposters", () => {
    const post = makePost({ isRepost: true, repostedBy: "Bob.Test" });
    expect(
      isFromModeratedActor(post, [{ did: "did:plc:a" }], []),
    ).toBe(true);
    expect(
      isFromModeratedActor(post, [{ handle: "alice.test" }], []),
    ).toBe(true);
    expect(
      isFromModeratedActor(post, [{ handle: "@bob.test" }], []),
    ).toBe(true);
    expect(
      isFromModeratedActor(post, [], [{ did: "did:plc:other" }]),
    ).toBe(false);
    expect(
      filterModeratedPosts(
        [
          post,
          makePost({
            id: "at://did:plc:c/app.bsky.feed.post/2",
            author: {
              did: "did:plc:c",
              name: "Carol",
              handle: "carol.test",
              initial: "C",
              tone: "rose",
            },
          }),
        ],
        [{ did: "did:plc:a" }],
        [],
      ).map((item) => item.id),
    ).toEqual(["at://did:plc:c/app.bsky.feed.post/2"]);
  });

  it("hides reposts from muted actors and filters by content languages", () => {
    const repost = makePost({
      isRepost: true,
      repostedBy: "Bob.Test",
      langs: ["en"],
    });
    expect(isRepostMuted(repost, ["@bob.test"])).toBe(true);
    expect(isRepostMuted(repost, ["alice.test"])).toBe(false);
    expect(isRepostMuted(makePost({ repostedBy: "bob.test" }), ["bob.test"])).toBe(false);
    expect(passesContentLanguages(repost, ["ja"])).toBe(false);
    expect(passesContentLanguages(repost, ["en"])).toBe(true);
    expect(passesContentLanguages(makePost(), ["ja"])).toBe(true);
    expect(isPostHidden(repost, { repostMutedActors: ["bob.test"] })).toBe(
      true,
    );
    expect(isPostHidden(repost, { contentLanguages: ["ja"] })).toBe(true);
  });
});
