import { describe, expect, it } from "vitest";
import {
  MIN_ACCOUNT_AGE_MS,
  accountEditWaitDays,
  canEditPost,
  editTimeRemaining,
  formatEditRemaining,
  imageAltTexts,
  POST_EDIT_WINDOW_MS,
} from "./postEdit";

const base = {
  author: { did: "did:plc:me", name: "Me", handle: "me.test", initial: "M", tone: "teal" as const },
  createdAt: "2026-01-01T00:00:00.000Z",
  indexedAt: null,
  editedAt: null,
  isRepost: false,
  optimistic: false,
};

describe("canEditPost", () => {
  const now = Date.parse("2026-01-01T00:01:00.000Z");

  it("allows editing own fresh unedited posts", () => {
    expect(canEditPost(base, "did:plc:me", now)).toBe(true);
  });

  it("rejects other authors, edited posts, reposts, optimistic posts, and expired windows", () => {
    expect(canEditPost(base, "did:plc:other", now)).toBe(false);
    expect(canEditPost(base, undefined, now)).toBe(false);
    expect(canEditPost({ ...base, editedAt: "2026-01-01T00:00:30.000Z" }, "did:plc:me", now)).toBe(false);
    expect(canEditPost({ ...base, isRepost: true }, "did:plc:me", now)).toBe(false);
    expect(canEditPost({ ...base, optimistic: true }, "did:plc:me", now)).toBe(false);
    expect(
      canEditPost(base, "did:plc:me", now + POST_EDIT_WINDOW_MS),
    ).toBe(false);
  });

  it("counts the window from indexedAt when present", () => {
    const post = {
      ...base,
      createdAt: "2025-12-01T00:00:00.000Z",
      indexedAt: "2026-01-01T00:00:00.000Z",
    };
    expect(canEditPost(post, "did:plc:me", now)).toBe(true);
    expect(editTimeRemaining(post, now)).toBe(4 * 60_000);
  });
});

describe("edit time helpers", () => {
  it("formats the remaining window", () => {
    expect(formatEditRemaining(5 * 60_000)).toBe("5:00");
    expect(formatEditRemaining(59_001)).toBe("1:00");
    expect(formatEditRemaining(-1)).toBe("0:00");
  });

  it("reports days until an account is old enough to edit", () => {
    const created = "2026-01-01T00:00:00.000Z";
    expect(accountEditWaitDays(created, Date.parse(created))).toBe(7);
    expect(
      accountEditWaitDays(created, Date.parse(created) + MIN_ACCOUNT_AGE_MS),
    ).toBe(0);
    expect(accountEditWaitDays(null, Date.parse(created))).toBe(0);
  });
});

describe("imageAltTexts", () => {
  it("extracts alts from image and record-with-media embeds", () => {
    expect(
      imageAltTexts({
        kind: "images",
        images: [{ url: "https://x.test/a.jpg", alt: "cat" }],
      }),
    ).toEqual(["cat"]);
    expect(
      imageAltTexts({
        kind: "recordWithMedia",
        record: null,
        collection: null,
        unavailable: null,
        media: {
          kind: "images",
          images: [{ url: "https://x.test/a.jpg", alt: "dog" }],
        },
      }),
    ).toEqual(["dog"]);
    expect(
      imageAltTexts({
        kind: "external",
        uri: "https://x.test",
        title: "t",
        description: "",
        source: null,
        readingTimeMinutes: null,
        article: false,
      }),
    ).toBeNull();
  });
});
