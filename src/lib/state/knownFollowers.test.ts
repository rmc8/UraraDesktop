import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  clearKnownFollowers,
  knownFollowersState,
  loadMoreKnownFollowers,
  openKnownFollowers,
} from "$lib/state/knownFollowers.svelte";

const alice = {
  did: "did:plc:alice",
  handle: "alice.test",
  displayName: "Alice",
  verified: true,
};
const bob = {
  did: "did:plc:bob",
  handle: "bob.test",
  displayName: "Bob",
};

describe("known followers state", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearKnownFollowers();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    clearKnownFollowers();
  });

  it("loads known followers and appends the next page", async () => {
    invokeMock.mockResolvedValueOnce({ actors: [alice], cursor: "next" });
    await openKnownFollowers("did:plc:alice");

    expect(invokeMock).toHaveBeenCalledWith("get_known_followers", {
      actor: "did:plc:alice",
      cursor: null,
    });
    expect(knownFollowersState.open).toBe(true);
    expect(knownFollowersState.actors).toEqual([alice]);
    expect(knownFollowersState.cursor).toBe("next");

    invokeMock.mockResolvedValueOnce({
      actors: [alice, bob],
      cursor: null,
    });
    await loadMoreKnownFollowers();

    expect(invokeMock).toHaveBeenLastCalledWith("get_known_followers", {
      actor: "did:plc:alice",
      cursor: "next",
    });
    expect(knownFollowersState.actors.map((actor) => actor.did)).toEqual([
      "did:plc:alice",
      "did:plc:bob",
    ]);
    expect(knownFollowersState.cursor).toBeNull();
  });
});
