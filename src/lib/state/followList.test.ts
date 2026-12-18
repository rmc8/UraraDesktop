import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  clearFollowList,
  followListState,
  loadMoreFollowList,
  openFollowList,
  setFollowTab,
} from "$lib/state/followList.svelte";

const alice = {
  did: "did:plc:alice",
  handle: "alice.test",
  displayName: "Alice",
};
const bob = {
  did: "did:plc:bob",
  handle: "bob.test",
  displayName: "Bob",
};

describe("follow list state", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearFollowList();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    clearFollowList();
  });

  it("loads following and switches to followers", async () => {
    invokeMock.mockResolvedValueOnce({ actors: [alice], cursor: "next" });
    await openFollowList("did:plc:alice", "follows");

    expect(invokeMock).toHaveBeenCalledWith("get_follows", {
      actor: "did:plc:alice",
      cursor: null,
    });
    expect(followListState.actors).toEqual([alice]);
    expect(followListState.cursor).toBe("next");

    invokeMock.mockResolvedValueOnce({ actors: [bob], cursor: null });
    await setFollowTab("followers");

    expect(invokeMock).toHaveBeenLastCalledWith("get_followers", {
      actor: "did:plc:alice",
      cursor: null,
    });
    expect(followListState.tab).toBe("followers");
    expect(followListState.actors).toEqual([bob]);
  });

  it("appends the next page without duplicates", async () => {
    invokeMock.mockResolvedValueOnce({ actors: [alice], cursor: "next" });
    await openFollowList("did:plc:alice", "follows");

    invokeMock.mockResolvedValueOnce({
      actors: [alice, bob],
      cursor: null,
    });
    await loadMoreFollowList();

    expect(invokeMock).toHaveBeenLastCalledWith("get_follows", {
      actor: "did:plc:alice",
      cursor: "next",
    });
    expect(followListState.actors.map((actor) => actor.did)).toEqual([
      "did:plc:alice",
      "did:plc:bob",
    ]);
    expect(followListState.cursor).toBeNull();
  });
});
