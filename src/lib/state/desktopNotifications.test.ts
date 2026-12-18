import { describe, expect, it } from "vitest";
import { notificationBody } from "$lib/state/desktopNotifications.svelte";

describe("notificationBody", () => {
  it("mentions the actor and appends post text", () => {
    const body = notificationBody({
      id: "n1",
      reason: "mention",
      author: { did: "did:plc:a", handle: "alice.test", displayName: "Alice" },
      text: "Hello from a test",
      indexedAt: "2026-01-01T00:00:00.000Z",
      isRead: false,
    });
    expect(body).toContain("Alice");
    expect(body).toContain("Hello from a test");
  });

  it("skips empty post text", () => {
    const body = notificationBody({
      id: "n2",
      reason: "follow",
      author: { did: "did:plc:b", handle: "bob.test" },
      text: "   ",
      indexedAt: "2026-01-01T00:00:00.000Z",
      isRead: false,
    });
    expect(body).toBe("bob.test followed you");
  });
});
