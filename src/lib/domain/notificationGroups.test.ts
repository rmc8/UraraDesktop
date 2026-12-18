import { afterEach, describe, expect, it } from "vitest";

import type { NotificationItem } from "$lib/domain/notificationModel";
import {
  filterNotifications,
  groupNotifications,
  notificationTarget,
  normalizeNotificationReason,
} from "$lib/domain/notificationGroups";
import { notificationText } from "$lib/domain/notificationFormat";
import { setLocale } from "$lib/state/i18n.svelte";

function item(
  id: string,
  reason: string,
  authorDid: string,
  overrides: Partial<NotificationItem> = {},
): NotificationItem {
  return {
    id: `at://${authorDid}/app.bsky.feed.like/${id}`,
    reason,
    author: {
      did: authorDid,
      name: authorDid.replace("did:plc:", ""),
      handle: `${authorDid.replace("did:plc:", "")}.test`,
      avatar: null,
      initial: authorDid.slice(-1).toUpperCase(),
      tone: "ink",
    },
    text: "",
    indexedAt: "2026-01-01T00:00:00.000Z",
    isRead: true,
    reasonSubject: null,
    ...overrides,
  };
}

describe("groupNotifications", () => {
  afterEach(() => {
    setLocale("en");
  });

  it("merges likes on the same post and deduplicates actors", () => {
    const subject = "at://did:plc:me/app.bsky.feed.post/1";
    const groups = groupNotifications([
      item("a", "like", "did:plc:alice", { reasonSubject: subject }),
      item("b", "like", "did:plc:bob", { reasonSubject: subject }),
      item("c", "like", "did:plc:alice", { reasonSubject: subject }),
      item("d", "like", "did:plc:carol", {
        reasonSubject: "at://did:plc:me/app.bsky.feed.post/2",
      }),
    ]);

    expect(groups).toHaveLength(2);
    expect(groups[0]).toMatchObject({
      id: `like|${subject}`,
      reason: "like",
      actorIds: ["did:plc:alice", "did:plc:bob"],
    });
    expect(groups[0].items).toHaveLength(3);
    expect(groups[1].actorIds).toEqual(["did:plc:carol"]);
  });

  it("keeps likes and reposts apart and groups follows together", () => {
    const subject = "at://did:plc:me/app.bsky.feed.post/1";
    const groups = groupNotifications([
      item("1", "like", "did:plc:alice", { reasonSubject: subject }),
      item("2", "repost", "did:plc:alice", { reasonSubject: subject }),
      item("3", "follow", "did:plc:alice"),
      item("4", "follow", "did:plc:bob"),
    ]);

    expect(groups.map((group) => group.id)).toEqual([
      `like|${subject}`,
      `repost|${subject}`,
      "follow",
    ]);
    expect(groups[2].actorIds).toEqual(["did:plc:alice", "did:plc:bob"]);
  });

  it("does not group mentions, replies, quotes, or subjectless likes", () => {
    const groups = groupNotifications([
      item("1", "mention", "did:plc:alice"),
      item("2", "mention", "did:plc:bob"),
      item("3", "reply", "did:plc:alice"),
      item("4", "quote", "did:plc:alice"),
      item("5", "like", "did:plc:alice"),
      item("6", "like", "did:plc:bob"),
    ]);

    expect(groups).toHaveLength(6);
  });

  it("normalizes via-repost reasons and marks a group read only when all are read", () => {
    const subject = "at://did:plc:me/app.bsky.feed.post/1";
    expect(normalizeNotificationReason("like-via-repost")).toBe("like");
    expect(normalizeNotificationReason("repost-via-repost")).toBe("repost");

    const groups = groupNotifications([
      item("1", "like-via-repost", "did:plc:alice", {
        reasonSubject: subject,
        isRead: true,
      }),
      item("2", "like", "did:plc:bob", {
        reasonSubject: subject,
        isRead: false,
      }),
    ]);

    expect(groups).toHaveLength(1);
    expect(groups[0].reason).toBe("like");
    expect(groups[0].isRead).toBe(false);
  });

  it("resolves navigation targets by reason", () => {
    const subject = "at://did:plc:me/app.bsky.feed.post/1";
    const like = groupNotifications([
      item("1", "like", "did:plc:alice", { reasonSubject: subject }),
    ])[0];
    expect(notificationTarget(like)).toEqual({ kind: "thread", uri: subject });

    const reply = groupNotifications([
      item("1", "reply", "did:plc:alice"),
    ])[0];
    expect(notificationTarget(reply)).toEqual({
      kind: "thread",
      uri: reply.items[0].id,
    });

    const follow = groupNotifications([
      item("1", "follow", "did:plc:alice"),
    ])[0];
    expect(notificationTarget(follow)).toEqual({
      kind: "profile",
      actor: "did:plc:alice",
    });
  });

  it("filters to mentions, replies, and quotes only", () => {
    const items = [
      item("1", "like", "did:plc:alice"),
      item("2", "mention", "did:plc:bob"),
      item("3", "reply", "did:plc:carol"),
      item("4", "quote", "did:plc:dave"),
      item("5", "follow", "did:plc:erin"),
      item("6", "mention", "did:plc:frank", {
        reasonSubject: "at://did:plc:me/app.bsky.feed.post/1",
      }),
    ];

    expect(filterNotifications(items, "all")).toHaveLength(6);
    expect(
      filterNotifications(items, "mentions").map((entry) => entry.reason),
    ).toEqual(["mention", "reply", "quote", "mention"]);
    expect(
      filterNotifications(items, "likes").map((entry) => entry.reason),
    ).toEqual(["like"]);
    expect(
      filterNotifications(
        [
          ...items,
          item("7", "repost", "did:plc:grace"),
          item("8", "like-via-repost", "did:plc:heidi"),
        ],
        "reposts",
      ).map((entry) => entry.reason),
    ).toEqual(["repost"]);
    expect(
      filterNotifications(
        [
          ...items,
          item("8", "like-via-repost", "did:plc:heidi"),
        ],
        "likes",
      ).map((entry) => entry.reason),
    ).toEqual(["like", "like-via-repost"]);
    expect(
      filterNotifications(items, "follows").map((entry) => entry.reason),
    ).toEqual(["follow"]);
  });

  it("formats single and grouped sentences in every locale", () => {
    const subject = "at://did:plc:me/app.bsky.feed.post/1";
    const grouped = groupNotifications([
      item("1", "like", "did:plc:alice", {
        reasonSubject: subject,
        text: "Nice post",
      }),
      item("2", "like", "did:plc:bob", { reasonSubject: subject }),
      item("3", "like", "did:plc:carol", { reasonSubject: subject }),
    ])[0];
    const single = groupNotifications([
      item("1", "like", "did:plc:alice", { reasonSubject: subject }),
    ])[0];

    expect(notificationText(grouped)).toBe(
      "alice and 2 more liked your post",
    );
    expect(notificationText(single)).toBe("alice liked your post");

    for (const locale of ["en", "ja", "de", "es", "fr", "ko", "pt"] as const) {
      setLocale(locale);
      const text = notificationText(grouped);
      expect(text).toContain("alice");
      expect(text).toContain("2");
      expect(text).not.toContain("{");
    }
  });
});
