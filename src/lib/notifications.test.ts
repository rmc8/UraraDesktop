import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/auth.svelte";
import {
  clearNotifications,
  loadMoreNotifications,
  loadNotifications,
  notificationsState,
} from "$lib/notifications.svelte";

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
    invokeMock.mockResolvedValueOnce({
      notifications: [wireNotification("n1", "like")],
      cursor: "next",
    });

    await loadNotifications();
    expect(notificationsState.status).toBe("ready");
    expect(notificationsState.items).toHaveLength(1);
    expect(notificationsState.items[0].author.name).toBe("Alice");

    invokeMock.mockResolvedValueOnce({
      notifications: [
        wireNotification("n1", "like"),
        wireNotification("n2", "follow"),
      ],
      cursor: null,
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

    invokeMock.mockResolvedValueOnce({
      notifications: [wireNotification("n1", "reply")],
    });

    await loadNotifications(true);
    expect(notificationsState.status).toBe("ready");
    expect(notificationsState.error).toBeNull();
    expect(notificationsState.items).toHaveLength(1);
  });
});
