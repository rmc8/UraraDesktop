import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  clearSavedLists,
  loadSavedLists,
  savedLists,
  type SavedListSummary,
} from "$lib/state/savedLists.svelte";

const LIST_URI = "at://did:plc:example/app.bsky.graph.list/friends";

describe("saved lists", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearSavedLists();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    clearSavedLists();
  });

  it("does not fetch while signed out", async () => {
    auth.status = "idle";

    await loadSavedLists();

    expect(invokeMock).not.toHaveBeenCalled();
    expect(savedLists.loaded).toBe(false);
  });

  it("loads lists once and caches until forced", async () => {
    const items: SavedListSummary[] = [{ uri: LIST_URI, name: "Friends" }];
    invokeMock.mockResolvedValue(items);

    await loadSavedLists();
    expect(invokeMock).toHaveBeenCalledWith("list_saved_lists");
    expect(savedLists.items).toEqual(items);
    expect(savedLists.loaded).toBe(true);

    await loadSavedLists();
    expect(invokeMock).toHaveBeenCalledTimes(1);

    await loadSavedLists(true);
    expect(invokeMock).toHaveBeenCalledTimes(2);
  });

  it("discards a response when the account changes mid-fetch", async () => {
    let resolve!: (value: SavedListSummary[]) => void;
    invokeMock.mockReturnValue(
      new Promise<SavedListSummary[]>((done) => {
        resolve = done;
      }),
    );

    const pending = loadSavedLists();
    expect(savedLists.loading).toBe(true);

    auth.selection = 2;
    resolve([{ uri: LIST_URI, name: "Friends" }]);
    await pending;

    expect(savedLists.items).toEqual([]);
    expect(savedLists.loaded).toBe(false);
    expect(savedLists.loading).toBe(false);
  });

  it("stores an error and allows retrying", async () => {
    invokeMock.mockRejectedValueOnce(new Error("offline"));

    await loadSavedLists();
    expect(savedLists.error).not.toBeNull();
    expect(savedLists.loaded).toBe(false);

    invokeMock.mockResolvedValueOnce([{ uri: LIST_URI, name: "Friends" }]);

    await loadSavedLists(true);
    expect(savedLists.error).toBeNull();
    expect(savedLists.items).toHaveLength(1);
    expect(savedLists.loaded).toBe(true);
  });
});
