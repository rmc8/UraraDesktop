import type { NotificationItem } from "$lib/domain/notificationModel";
import type { PostAuthor } from "$lib/domain/post";

export const KNOWN_NOTIFICATION_REASONS = new Set([
  "like",
  "repost",
  "follow",
  "mention",
  "reply",
  "quote",
]);

export interface GroupedNotification {
  /** Stable key used for `{#each}` and derived from the grouping rule. */
  id: string;
  /** Normalized reason shared by every item in the group. */
  reason: string;
  items: NotificationItem[];
  /** Distinct actors in first-seen order. */
  actors: PostAuthor[];
  /** Author order preserved in `actors`; ids let tests assert dedup. */
  actorIds: string[];
  previewText: string;
  latestIndexedAt: string;
  isRead: boolean;
}

export type NotificationTarget =
  | { kind: "thread"; uri: string }
  | { kind: "profile"; actor: string };

/**
 * Bluesky reports interactions that happen through a repost with a suffix.
 * They behave like plain likes/reposts for grouping and navigation.
 */
export function normalizeNotificationReason(reason: string): string {
  if (reason === "like-via-repost") return "like";
  if (reason === "repost-via-repost") return "repost";
  return reason;
}

function groupKey(item: NotificationItem, reason: string): string {
  if (reason === "like" || reason === "repost") {
    return item.reasonSubject
      ? `${reason}|${item.reasonSubject}`
      : `item|${item.id}`;
  }
  if (reason === "follow") return "follow";
  return `item|${item.id}`;
}

/**
 * Collapse notifications the way Urara Android does: likes/reposts on the same
 * post merge, follows merge into one row, and mentions/replies/quotes stay
 * individual. Insertion order (newest first) is preserved per group.
 */
export function groupNotifications(
  items: readonly NotificationItem[],
): GroupedNotification[] {
  const buckets = new Map<string, NotificationItem[]>();
  for (const item of items) {
    const key = groupKey(item, normalizeNotificationReason(item.reason));
    const bucket = buckets.get(key);
    if (bucket) bucket.push(item);
    else buckets.set(key, [item]);
  }

  const groups: GroupedNotification[] = [];
  for (const [id, entries] of buckets) {
    const first = entries[0];
    const seen = new Set<string>();
    const actors: PostAuthor[] = [];
    const actorIds: string[] = [];
    for (const entry of entries) {
      const actorId = entry.author.did ?? entry.author.handle;
      if (seen.has(actorId)) continue;
      seen.add(actorId);
      actors.push(entry.author);
      actorIds.push(actorId);
    }
    groups.push({
      id,
      reason: normalizeNotificationReason(first.reason),
      items: entries,
      actors,
      actorIds,
      previewText: entries.find((entry) => entry.text.trim() !== "")?.text ?? "",
      latestIndexedAt: first.indexedAt,
      isRead: entries.every((entry) => entry.isRead),
    });
  }
  return groups;
}

export type NotificationFilter =
  | "all"
  | "mentions"
  | "likes"
  | "reposts"
  | "follows";

/** Filter raw notifications before grouping by interaction type. */
export function filterNotifications(
  items: NotificationItem[],
  filter: NotificationFilter,
): NotificationItem[] {
  if (filter === "all") return items;
  return items.filter((item) => {
    const reason = normalizeNotificationReason(item.reason);
    switch (filter) {
      case "mentions":
        return reason === "mention" || reason === "reply" || reason === "quote";
      case "likes":
        return reason === "like";
      case "reposts":
        return reason === "repost";
      case "follows":
        return reason === "follow";
    }
  });
}

/** Resolve where clicking a grouped notification should navigate. */
export function notificationTarget(
  group: GroupedNotification,
): NotificationTarget | null {
  const first = group.items[0];
  if (!first) return null;
  if (group.reason === "like" || group.reason === "repost") {
    if (first.reasonSubject) {
      return { kind: "thread", uri: first.reasonSubject };
    }
  } else if (
    group.reason === "mention" ||
    group.reason === "reply" ||
    group.reason === "quote"
  ) {
    return { kind: "thread", uri: first.id };
  }
  if (first.author.did) {
    return { kind: "profile", actor: first.author.did };
  }
  return null;
}
