import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  blockModerationList,
  loadModerationLists,
  moderationUi,
  muteModerationList,
  unblockModerationList,
} from "$lib/state/moderation.svelte";

const modlist = {
  uri: "at://did:plc:me/app.bsky.graph.list/1",
  name: "Spam",
  description: "Spam accounts",
  listItemCount: 1,
  muted: false,
  blocked: false,
  blockUri: null,
  creatorHandle: "me.test",
};

describe("moderation list state", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    moderationUi.modlists = [];
    moderationUi.error = null;
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    moderationUi.modlists = [];
  });

  it("loads moderation lists alongside mutes, blocks, and labelers", async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === "get_moderation_lists") return Promise.resolve([modlist]);
      return Promise.resolve([]);
    });

    await loadModerationLists();

    expect(invokeMock).toHaveBeenCalledWith("get_moderation_lists");
    expect(moderationUi.modlists).toEqual([modlist]);
  });

  it("updates list state after mute and block actions", async () => {
    moderationUi.modlists = [{ ...modlist }];
    invokeMock.mockResolvedValueOnce(undefined);
    await muteModerationList(modlist.uri);
    expect(invokeMock).toHaveBeenLastCalledWith("mute_moderation_list", {
      list: modlist.uri,
    });
    expect(moderationUi.modlists[0].muted).toBe(true);

    invokeMock.mockResolvedValueOnce(
      "at://did:plc:me/app.bsky.graph.listblock/2",
    );
    await blockModerationList(modlist.uri);
    expect(invokeMock).toHaveBeenLastCalledWith("block_moderation_list", {
      list: modlist.uri,
    });
    expect(moderationUi.modlists[0].blocked).toBe(true);
    expect(moderationUi.modlists[0].blockUri).toBe(
      "at://did:plc:me/app.bsky.graph.listblock/2",
    );

    invokeMock.mockResolvedValueOnce(undefined);
    await unblockModerationList(
      modlist.uri,
      "at://did:plc:me/app.bsky.graph.listblock/2",
    );
    expect(invokeMock).toHaveBeenLastCalledWith("unblock_moderation_list", {
      blockUri: "at://did:plc:me/app.bsky.graph.listblock/2",
    });
    expect(moderationUi.modlists[0].blocked).toBe(false);
    expect(moderationUi.modlists[0].blockUri).toBeNull();
  });
});
