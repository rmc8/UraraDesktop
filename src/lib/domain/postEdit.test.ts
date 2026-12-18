import { describe, expect, it } from "vitest";
import { canEditPost, POST_EDIT_WINDOW_MS } from "./postEdit";

const base = {
  author: { did: "did:plc:me", name: "Me", handle: "me.test", initial: "M", tone: "teal" as const },
  createdAt: "2026-01-01T00:00:00.000Z",
  editedAt: null,
  isRepost: false,
};

describe("canEditPost", () => {
  const now = Date.parse("2026-01-01T00:01:00.000Z");

  it("allows editing own fresh unedited posts", () => {
    expect(canEditPost(base, "did:plc:me", now)).toBe(true);
  });

  it("rejects other authors, edited posts, reposts, and expired windows", () => {
    expect(canEditPost(base, "did:plc:other", now)).toBe(false);
    expect(canEditPost(base, undefined, now)).toBe(false);
    expect(canEditPost({ ...base, editedAt: "2026-01-01T00:00:30.000Z" }, "did:plc:me", now)).toBe(false);
    expect(canEditPost({ ...base, isRepost: true }, "did:plc:me", now)).toBe(false);
    expect(
      canEditPost(base, "did:plc:me", now + POST_EDIT_WINDOW_MS),
    ).toBe(false);
  });
});
