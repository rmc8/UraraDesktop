import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  clearNotifications,
  loadMoreNotifications,
  loadNotifications,
  notificationUnread,
  notificationsState,
  refreshUnreadCount,
} from "$lib/state/notifications.svelte";

function wireNotification(id: string, reason: string) {
  return {
    id,
    reason,
    author: { did: "did:plc:alice", handle: "alice.test", displayName: "Alice" },
    text: reason === "follow" ? "" : "Nice post",
    indexedAt: "2026-01-01T00:00:00.000Z",
    isRead: false,
  };
}

describe("notifications state", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearNotifications();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    clearNotifications();
  });

  it("loads the first page and appends deduplicated pages", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_notifications") {
        return Promise.resolve({
          notifications: [wireNotification("n1", "like")],
          cursor: "next",
        });
      }
      return Promise.resolve(undefined);
    });

    await loadNotifications();
    await Promise.resolve();
    expect(notificationsState.status).toBe("ready");
    expect(notificationsState.items).toHaveLength(1);
    expect(notificationsState.items[0].author.name).toBe("Alice");

    invokeMock.mockImplementation((command: string) => {
      if (command === "get_notifications") {
        return Promise.resolve({
          notifications: [
            wireNotification("n1", "like"),
            wireNotification("n2", "follow"),
          ],
          cursor: null,
        });
      }
      return Promise.resolve(undefined);
    });

    await loadMoreNotifications();
    expect(notificationsState.items.map((item) => item.id)).toEqual([
      "n1",
      "n2",
    ]);
    expect(notificationsState.cursor).toBeNull();
  });

  it("stores errors and recovers on forced reload", async () => {
    invokeMock.mockRejectedValueOnce(new Error("offline"));

    await loadNotifications();
    expect(notificationsState.status).toBe("error");
    expect(notificationsState.error).not.toBeNull();

    invokeMock.mockImplementation((command: string) => {
      if (command === "get_notifications") {
        return Promise.resolve({
          notifications: [wireNotification("n1", "reply")],
          cursor: null,
        });
      }
      return Promise.resolve(undefined);
    });

    await loadNotifications(true);
    await Promise.resolve();
    expect(notificationsState.status).toBe("ready");
    expect(notificationsState.error).toBeNull();
    expect(notificationsState.items).toHaveLength(1);
  });

  it("marks unread notifications seen and refreshes the badge count", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_notifications") {
        return Promise.resolve({
          notifications: [
            {
              ...wireNotification("n1", "like"),
              reasonSubject: "at://did:plc:bob/app.bsky.feed.post/1",
            },
          ],
          cursor: null,
        });
      }
      if (command === "get_unread_count") return Promise.resolve(4);
      return Promise.resolve(undefined);
    });

    await loadNotifications();
    await Promise.resolve();
    expect(notificationsState.items[0].reasonSubject).toBe(
      "at://did:plc:bob/app.bsky.feed.post/1",
    );
    expect(notificationsState.items[0].isRead).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("update_notifications_seen");

    await refreshUnreadCount();
    expect(notificationUnread.count).toBe(4);
  });

  it("passes the priority flag and reloads when it changes", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_notifications") {
        return Promise.resolve({
          notifications: [wireNotification("n1", "like")],
          cursor: null,
        });
      }
      return Promise.resolve(undefined);
    });

    await loadNotifications(false, true);
    await Promise.resolve();
    expect(invokeMock).toHaveBeenCalledWith("get_notifications", {
      cursor: null,
      priority: true,
    });
    expect(notificationsState.priority).toBe(true);

    invokeMock.mockClear();
    await loadNotifications(false, true);
    expect(invokeMock).not.toHaveBeenCalledWith("get_notifications", {
      cursor: null,
      priority: true,
    });

    await loadNotifications(false, false);
    await Promise.resolve();
    expect(invokeMock).toHaveBeenCalledWith("get_notifications", {
      cursor: null,
      priority: false,
    });
  });
});
