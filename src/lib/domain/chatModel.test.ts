import { describe, expect, it } from "vitest";
import { groupReactions, isGroupConvo } from "$lib/domain/chatModel";

describe("chatModel", () => {
  it("groups reactions by value and marks mine", () => {
    const groups = groupReactions(
      [
        { value: "👍", senderDid: "did:plc:me", createdAt: "2026-01-01T00:00:00Z" },
        { value: "👍", senderDid: "did:plc:alice", createdAt: "2026-01-01T00:00:01Z" },
        { value: "🎉", senderDid: "did:plc:alice", createdAt: "2026-01-01T00:00:02Z" },
      ],
      "did:plc:me",
    );

    expect(groups).toEqual([
      { value: "👍", count: 2, mine: true },
      { value: "🎉", count: 1, mine: false },
    ]);
  });

  it("treats kind=group or more than two members as a group convo", () => {
    const base = {
      id: "convo-1",
      members: [
        { did: "did:plc:me", handle: "me.test" },
        { did: "did:plc:alice", handle: "alice.test" },
      ],
      unreadCount: 0,
      muted: false,
    };
    expect(isGroupConvo(base)).toBe(false);
    expect(isGroupConvo({ ...base, kind: "group" })).toBe(true);
    expect(
      isGroupConvo({
        ...base,
        members: [
          ...base.members,
          { did: "did:plc:bob", handle: "bob.test" },
        ],
      }),
    ).toBe(true);
  });
});
