import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  addListMember,
  clearSavedLists,
  createSavedList,
  deleteSavedList,
  fetchListMembers,
  removeListMember,
  savedLists,
  updateSavedList,
} from "$lib/state/savedLists.svelte";

const list = {
  uri: "at://did:plc:me/app.bsky.graph.list/1",
  name: "Friends",
  description: "People",
};

describe("saved lists state", () => {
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

  it("creates, updates, deletes a list and reloads saved lists", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "list_saved_lists") return Promise.resolve([list]);
      return Promise.resolve("at://did:plc:me/app.bsky.graph.list/1");
    });

    expect(await createSavedList(" Friends ", " People ")).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("create_list", {
      name: "Friends",
      description: "People",
    });
    expect(savedLists.items).toEqual([list]);

    expect(await updateSavedList(list.uri, " Close ", " Notes ")).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("update_list", {
      uri: list.uri,
      name: "Close",
      description: "Notes",
    });

    expect(await deleteSavedList(list.uri)).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("delete_list", { uri: list.uri });
  });

  it("adds and removes list members and fetches members", async () => {
    const members = [
      {
        uri: "at://did:plc:me/app.bsky.graph.listitem/1",
        did: "did:plc:alice",
        handle: "alice.test",
        displayName: "Alice",
      },
    ];
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_list_members") {
        return Promise.resolve({ members, cursor: "next" });
      }
      if (command === "add_list_member") {
        return Promise.resolve("at://did:plc:me/app.bsky.graph.listitem/1");
      }
      if (command === "list_saved_lists") return Promise.resolve([list]);
      return Promise.resolve(undefined);
    });

    const page = await fetchListMembers(list.uri);
    expect(invokeMock).toHaveBeenCalledWith("get_list_members", {
      uri: list.uri,
      cursor: null,
    });
    expect(page.members).toEqual(members);
    expect(page.cursor).toBe("next");

    expect(await addListMember(list.uri, " alice.test ")).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("add_list_member", {
      uri: list.uri,
      actor: "alice.test",
    });

    expect(await removeListMember(members[0]!.uri)).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("remove_list_member", {
      item: members[0]!.uri,
    });
  });

  it("stores an error when a list mutation fails", async () => {
    invokeMock.mockRejectedValueOnce(new Error("offline"));

    expect(await createSavedList("Friends", "")).toBe(false);
    expect(savedLists.error?.detail).toBe("offline");
    expect(savedLists.saving).toBe(false);
  });
});
