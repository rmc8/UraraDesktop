import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  clearSavedFeeds,
  loadSavedFeeds,
  savedFeeds,
  type SavedFeedSummary,
} from "$lib/state/savedFeeds.svelte";

describe("saved feeds", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearSavedFeeds();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    clearSavedFeeds();
  });

  it("does not fetch while signed out", async () => {
    auth.status = "idle";

    await loadSavedFeeds();

    expect(invokeMock).not.toHaveBeenCalled();
    expect(savedFeeds.loaded).toBe(false);
  });

  it("loads saved feeds once and caches until forced", async () => {
    const items: SavedFeedSummary[] = [
      { uri: "at://did:plc:example/app.bsky.feed.generator/custom", title: "Custom" },
    ];
    invokeMock.mockResolvedValue(items);

    await loadSavedFeeds();
    expect(invokeMock).toHaveBeenCalledWith("list_saved_feeds");
    expect(savedFeeds.items).toEqual(items);
    expect(savedFeeds.loaded).toBe(true);

    await loadSavedFeeds();
    expect(invokeMock).toHaveBeenCalledTimes(1);

    await loadSavedFeeds(true);
    expect(invokeMock).toHaveBeenCalledTimes(2);
  });

  it("discards a response when the account changes mid-fetch", async () => {
    let resolve!: (value: SavedFeedSummary[]) => void;
    invokeMock.mockReturnValue(
      new Promise<SavedFeedSummary[]>((done) => {
        resolve = done;
      }),
    );

    const pending = loadSavedFeeds();
    expect(savedFeeds.loading).toBe(true);

    auth.selection = 2;
    resolve([{ uri: "at://did:plc:example/app.bsky.feed.generator/custom", title: "Custom" }]);
    await pending;

    expect(savedFeeds.items).toEqual([]);
    expect(savedFeeds.loaded).toBe(false);
    expect(savedFeeds.loading).toBe(false);
  });

  it("stores an error and allows retrying", async () => {
    invokeMock.mockRejectedValueOnce(new Error("network down"));

    await loadSavedFeeds();
    expect(savedFeeds.error).not.toBeNull();
    expect(savedFeeds.loaded).toBe(false);

    invokeMock.mockResolvedValueOnce([
      { uri: "at://did:plc:example/app.bsky.feed.generator/custom", title: "Custom" },
    ]);

    await loadSavedFeeds(true);
    expect(savedFeeds.error).toBeNull();
    expect(savedFeeds.items).toHaveLength(1);
    expect(savedFeeds.loaded).toBe(true);
  });
});
