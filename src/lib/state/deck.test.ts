import { beforeEach, describe, expect, it } from "vitest";
import { DECK_COLUMN_WIDTH_DEFAULT, columnWidth } from "$lib/domain/deckModel";
import { closeDeckAddDialog, closeDeckManage, deckAddUi, deckManageUi, deckUi, focusColumn, openDeckAddDialog, openDeckManage, setActiveColumn } from "$lib/state/deckUi.svelte";
import { addColumn, createWorkspace, deck, deckDisplay, deleteWorkspace, ensureColumn, hasColumnKind, hasFeedColumn, hasTargetColumn, initDeck, moveColumn, moveColumnTo, openProfileColumn, openThreadColumn, openTopicColumn, removeColumn, removeEphemeralColumns, renameWorkspace, setColumnTitle, setDeckDisplayMode, switchDeckAccount, switchWorkspace, updateColumnSettings } from "$lib/state/deck.svelte";
import { displayColumnTitle } from "$lib/domain/deckPresentation";

import { searchColumnState } from "$lib/state/search.svelte";

const STORAGE_KEY = "urara-desktop.deck";
const FEED_URI = "at://did:plc:example/app.bsky.feed.generator/custom";

function storedColumns() {
  const raw = localStorage.getItem(STORAGE_KEY);
  if (!raw) return [];
  const parsed = JSON.parse(raw);
  if (Array.isArray(parsed)) return parsed;
  const workspace = parsed.workspaces?.find(
    (item: { id: string }) => item.id === parsed.activeId,
  );
  return workspace?.columns ?? [];
}

describe("displayColumnTitle", () => {
  it("hides raw AT-URI titles while keeping real titles", () => {
    expect(displayColumnTitle("at://did:plc:x/app.bsky.feed.generator/y")).toBe(
      "",
    );
    expect(displayColumnTitle("  at://did:plc:x/app.bsky.feed.generator/y ")).toBe(
      "",
    );
    expect(displayColumnTitle("  Custom feed ")).toBe("Custom feed");
    expect(displayColumnTitle(undefined)).toBe("");
  });
});

describe("deck columns", () => {
  beforeEach(() => {
    localStorage.clear();
    initDeck();
  });

  it("defaults to following, discover, and bookmarks", () => {
    expect(deck.columns.map((column) => column.kind)).toEqual([
      "following",
      "discover",
      "bookmarks",
    ]);
  });

  it("restores valid saved columns and drops malformed entries", () => {
    localStorage.setItem(
      STORAGE_KEY,
      JSON.stringify([
        { id: "a", kind: "following" },
        { id: "b", kind: "feed" },
        {
          id: "c",
          kind: "feed",
          target: FEED_URI,
          title: "Custom",
        },
        { id: "c", kind: "discover" },
        { id: "d", kind: "unknown" },
        { id: "t", kind: "topic", target: "#urara" },
        { id: "t2", kind: "topic" },
        "not-an-object",
      ]),
    );

    initDeck();

    expect(deck.columns).toEqual([
      { id: "a", kind: "following" },
      { id: "c", kind: "feed", target: FEED_URI, title: "Custom" },
      { id: "t", kind: "topic", target: "#urara" },
    ]);
  });

  it("falls back to defaults when storage is invalid", () => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify([]));
    initDeck();

    expect(deck.columns.map((column) => column.kind)).toEqual([
      "following",
      "discover",
      "bookmarks",
    ]);

    localStorage.setItem(STORAGE_KEY, "{not json");
    initDeck();

    expect(deck.columns.map((column) => column.kind)).toEqual([
      "following",
      "discover",
      "bookmarks",
    ]);
  });

  it("prevents duplicate built-in and custom feed columns", () => {
    expect(addColumn("following")).toBeNull();

    const id = addColumn("feed", FEED_URI, "Custom");
    expect(typeof id).toBe("string");
    expect(hasColumnKind("following")).toBe(true);
    expect(hasFeedColumn(FEED_URI)).toBe(true);

    expect(addColumn("feed", FEED_URI)).toBeNull();
    expect(addColumn("feed", "   ")).toBeNull();
  });

  it("persists likes, author, and list columns without duplicates", () => {
    const likes = addColumn("likes");
    expect(likes).toEqual(expect.any(String));
    expect(addColumn("likes")).toBeNull();

    const media = addColumn("media");
    expect(media).toEqual(expect.any(String));
    expect(addColumn("media")).toBeNull();

    const replies = addColumn("replies");
    expect(replies).toEqual(expect.any(String));
    expect(addColumn("replies")).toBeNull();

    const reposts = addColumn("reposts");
    expect(reposts).toEqual(expect.any(String));
    expect(addColumn("reposts")).toBeNull();

    const author = addColumn("author", "did:plc:alice", "My posts");
    expect(author).toEqual(expect.any(String));
    expect(addColumn("author", "did:plc:alice")).toBeNull();
    expect(addColumn("author", "  ")).toBeNull();

    const listUri = "at://did:plc:alice/app.bsky.graph.list/1";
    const list = addColumn("list", listUri, "Friends");
    expect(list).toEqual(expect.any(String));
    expect(hasTargetColumn("list", listUri)).toBe(true);
    expect(addColumn("list", listUri)).toBeNull();

    initDeck();
    expect(deck.columns).toEqual(
      expect.arrayContaining([
        { id: likes, kind: "likes" },
        { id: media, kind: "media" },
        { id: replies, kind: "replies" },
        { id: reposts, kind: "reposts" },
        { id: author, kind: "author", target: "did:plc:alice", title: "My posts" },
        { id: list, kind: "list", target: listUri, title: "Friends" },
      ]),
    );
  });

  it("persists targeted author feed columns without duplicates", () => {
    const media = addColumn("author-media", "alice.test", "Media (alice.test)");
    expect(media).toEqual(expect.any(String));
    expect(addColumn("author-media", "alice.test")).toBeNull();
    expect(addColumn("author-media", "  ")).toBeNull();

    const replies = addColumn("author-replies", "did:plc:alice");
    const reposts = addColumn("author-reposts", "did:plc:alice");
    const likes = addColumn("author-likes", "did:plc:alice");
    expect(replies).toEqual(expect.any(String));
    expect(reposts).toEqual(expect.any(String));
    expect(likes).toEqual(expect.any(String));

    initDeck();
    expect(deck.columns).toEqual(
      expect.arrayContaining([
        {
          id: media,
          kind: "author-media",
          target: "alice.test",
          title: "Media (alice.test)",
        },
        { id: replies, kind: "author-replies", target: "did:plc:alice" },
        { id: reposts, kind: "author-reposts", target: "did:plc:alice" },
        { id: likes, kind: "author-likes", target: "did:plc:alice" },
      ]),
    );
  });

  it("persists add, move, and remove", () => {
    const id = addColumn("feed", FEED_URI, "Custom");
    expect(id).not.toBeNull();
    expect(deck.columns.at(-1)).toMatchObject({
      id,
      kind: "feed",
      target: FEED_URI,
      title: "Custom",
    });

    const stored = storedColumns();
    expect(stored).toHaveLength(4);

    moveColumn(id!, -1);
    expect(deck.columns.map((column) => column.kind)).toEqual([
      "following",
      "discover",
      "feed",
      "bookmarks",
    ]);

    moveColumn(id!, -1);
    expect(deck.columns.map((column) => column.kind)).toEqual([
      "following",
      "feed",
      "discover",
      "bookmarks",
    ]);

    removeColumn(id!);
    expect(deck.columns.map((column) => column.kind)).toEqual([
      "following",
      "discover",
      "bookmarks",
    ]);
  });

  it("adds persistent utility columns once and focuses them", () => {
    const notifications = ensureColumn("notifications");
    expect(notifications).toEqual(expect.any(String));
    expect(deck.columns.at(-1)).toMatchObject({
      id: notifications,
      kind: "notifications",
    });
    expect(ensureColumn("notifications")).toBe(notifications);

    expect(addColumn("search")).toEqual(expect.any(String));
    expect(addColumn("messages")).toEqual(expect.any(String));
    expect(deck.columns.filter((column) => column.kind === "search")).toHaveLength(1);

    const stored = storedColumns();
    expect(stored.map((column: { kind: string }) => column.kind)).toEqual([
      "following",
      "discover",
      "bookmarks",
      "notifications",
      "search",
      "messages",
    ]);

    initDeck();
    expect(deck.columns.map((column) => column.kind)).toContain(
      "notifications",
    );
    expect(deck.columns.map((column) => column.kind)).toContain("messages");
  });

  it("opens ephemeral profile columns without persisting them", () => {
    expect(openProfileColumn("   ")).toBeNull();
    addColumn("feed", FEED_URI, "Custom");

    const alice = openProfileColumn("did:plc:alice");
    expect(alice).toEqual(expect.any(String));
    expect(deck.columns.at(-1)).toMatchObject({
      id: alice,
      kind: "profile",
      target: "did:plc:alice",
    });
    expect(openProfileColumn("did:plc:alice")).toBe(alice);

    const bob = openProfileColumn("did:plc:bob");
    expect(bob).not.toBe(alice);
    expect(deck.columns.filter((column) => column.kind === "profile")).toHaveLength(2);

    const stored = storedColumns();
    expect(stored).toHaveLength(4);
    expect(
      stored.some((column: { kind: string }) => column.kind === "profile"),
    ).toBe(false);

    initDeck();
    expect(deck.columns.some((column) => column.kind === "profile")).toBe(
      false,
    );

    openProfileColumn("did:plc:alice");
    openProfileColumn("did:plc:bob");
    removeEphemeralColumns();
    expect(deck.columns.some((column) => column.kind === "profile")).toBe(
      false,
    );
  });

  it("opens persisted topic columns without duplicates", () => {
    const first = openTopicColumn("#urara");
    expect(first).toEqual(expect.any(String));
    expect(deck.columns.at(-1)).toMatchObject({
      id: first,
      kind: "topic",
      target: "#urara",
    });
    expect(openTopicColumn("#urara")).toBe(first);
    expect(openTopicColumn("   ")).toBeNull();

    const stored = storedColumns();
    expect(
      stored.some(
        (column: { kind: string; target?: string }) =>
          column.kind === "topic" && column.target === "#urara",
      ),
    ).toBe(true);

    initDeck();
    expect(deck.columns.find((column) => column.kind === "topic")).toMatchObject(
      { target: "#urara" },
    );
  });

  it("opens ephemeral thread columns without persisting them", () => {
    const threadUri = "at://did:plc:alice/app.bsky.feed.post/1";
    const threadId = openThreadColumn(threadUri);
    expect(threadId).toEqual(expect.any(String));
    expect(deck.columns.at(-1)).toMatchObject({
      id: threadId,
      kind: "thread",
      target: threadUri,
    });
    expect(openThreadColumn(threadUri)).toBe(threadId);
    expect(openThreadColumn("  ")).toBeNull();

    const stored = storedColumns();
    expect(
      stored.some((column: { kind: string }) => column.kind === "thread"),
    ).toBe(false);

    initDeck();
    expect(deck.columns.some((column) => column.kind === "thread")).toBe(
      false,
    );

    openThreadColumn(threadUri);
    removeEphemeralColumns();
    expect(deck.columns.some((column) => column.kind === "thread")).toBe(false);
  });

  it("keeps separate decks per account and migrates the legacy deck", () => {
    expect(addColumn("feed", FEED_URI, "Custom")).toEqual(expect.any(String));

    switchDeckAccount("did:plc:alice");
    expect(deck.columns.some((column) => column.kind === "feed")).toBe(true);
    expect(addColumn("likes")).toEqual(expect.any(String));

    switchDeckAccount("did:plc:bob");
    expect(deck.columns.map((column) => column.kind)).toEqual([
      "following",
      "discover",
      "bookmarks",
    ]);
    expect(addColumn("replies")).toEqual(expect.any(String));

    switchDeckAccount("did:plc:alice");
    expect(deck.columns.map((column) => column.kind)).toEqual(
      expect.arrayContaining(["feed", "likes"]),
    );
    expect(deck.columns.some((column) => column.kind === "replies")).toBe(
      false,
    );

    switchDeckAccount(null);
    expect(deck.columns.some((column) => column.kind === "feed")).toBe(false);
  });

  it("ignores moves beyond the ends", () => {
    const first = deck.columns[0].id;
    const last = deck.columns.at(-1)!.id;

    moveColumn(first, -1);
    moveColumn(last, 1);

    expect(deck.columns.map((column) => column.kind)).toEqual([
      "following",
      "discover",
      "bookmarks",
    ]);
  });

  it("persists and restores column settings", () => {
    const column = deck.columns[0];
    expect(columnWidth(column)).toBe(DECK_COLUMN_WIDTH_DEFAULT);

    updateColumnSettings(column.id, {
      width: 500,
      hideReplies: true,
      hideReposts: true,
      autoRefresh: false,
    });

    const updated = deck.columns[0];
    expect(updated.settings).toEqual({
      width: 500,
      hideReplies: true,
      hideReposts: true,
      autoRefresh: false,
    });
    expect(columnWidth(updated)).toBe(500);

    initDeck();
    expect(deck.columns[0].settings).toEqual({
      width: 500,
      hideReplies: true,
      hideReposts: true,
      autoRefresh: false,
      autoRefreshSeconds: 0,
    });
  });

  it("migrates legacy width presets and clamps numeric widths", () => {
    localStorage.setItem(
      STORAGE_KEY,
      JSON.stringify([
        { id: "a", kind: "following", settings: { width: "wide" } },
        { id: "b", kind: "discover", settings: { width: 900 } },
        { id: "c", kind: "bookmarks", settings: { width: 100 } },
      ]),
    );

    initDeck();

    expect(deck.columns.map((column) => column.settings?.width)).toEqual([
      420,
      640,
      240,
    ]);
    expect(deck.columns.map(columnWidth)).toEqual([420, 640, 240]);
  });

  it("persists realtime refresh on a following column", () => {
    const column = deck.columns[0];
    updateColumnSettings(column.id, { autoRefreshSeconds: -1 });

    initDeck();

    expect(deck.columns[0].settings?.autoRefreshSeconds).toBe(-1);
  });

  it("drops invalid saved column settings", () => {
    localStorage.setItem(
      STORAGE_KEY,
      JSON.stringify([
        {
          id: "a",
          kind: "following",
          settings: {
            width: "huge",
            hideReplies: "yes",
            hideReposts: true,
            autoRefresh: 1,
          },
        },
        { id: "b", kind: "discover", settings: "bad" },
      ]),
    );

    initDeck();

    expect(deck.columns).toEqual([
      { id: "a", kind: "following", settings: { hideReposts: true } },
      { id: "b", kind: "discover" },
    ]);
  });

  it("reorders columns to an explicit index and persists it", () => {
    const ids = deck.columns.map((column) => column.id);
    const [following, discover, bookmarks] = ids;

    moveColumnTo(following!, 2);
    expect(deck.columns.map((column) => column.id)).toEqual([
      discover,
      bookmarks,
      following,
    ]);

    moveColumnTo(following!, 1.9);
    expect(deck.columns.map((column) => column.id)).toEqual([
      discover,
      following,
      bookmarks,
    ]);

    moveColumnTo(following!, -10);
    expect(deck.columns[0]?.id).toBe(following);
    moveColumnTo(following!, 99);
    expect(deck.columns.at(-1)?.id).toBe(following);

    moveColumnTo("missing", 0);
    moveColumnTo(following!, Number.NaN);

    const stored = storedColumns();
    expect(stored.map((column: { id: string }) => column.id)).toEqual(
      deck.columns.map((column) => column.id),
    );
  });

  it("tracks and clears the focused and active column", () => {
    const first = deck.columns[0]!.id;
    const second = deck.columns[1]!.id;

    focusColumn(first);
    expect(deckUi.focusColumnId).toBe(first);
    expect(deckUi.activeColumnId).toBe(first);

    setActiveColumn(second);
    expect(deckUi.focusColumnId).toBe(first);
    expect(deckUi.activeColumnId).toBe(second);

    removeColumn(second);
    expect(deckUi.activeColumnId).toBeNull();

    focusColumn(first);
    removeColumn(first);
    expect(deckUi.focusColumnId).toBeNull();
  });

  it("creates search column state when adding and restoring", () => {
    const id = addColumn("search");
    expect(id).not.toBeNull();
    const missing = searchColumnState("missing-search-column");
    expect(searchColumnState(id!)).not.toBe(missing);

    initDeck();
    const restored = deck.columns.find((column) => column.kind === "search");
    expect(restored).toBeTruthy();
    expect(searchColumnState(restored!.id)).not.toBe(missing);
  });

  it("persists a display title on a column", () => {
    const id = addColumn("search")!;
    setColumnTitle(id, "  cats  ");

    expect(deck.columns.find((column) => column.id === id)?.title).toBe(
      "cats",
    );
    initDeck();
    expect(deck.columns.find((column) => column.id === id)?.title).toBe(
      "cats",
    );

    setColumnTitle(id, "");
    expect(deck.columns.find((column) => column.id === id)?.title).toBeUndefined();
  });

  it("toggles deck dialog state from the sidebar actions", () => {
    openDeckManage();
    expect(deckManageUi.open).toBe(true);
    closeDeckManage();
    expect(deckManageUi.open).toBe(false);

    openDeckAddDialog();
    expect(deckAddUi.open).toBe(true);
    closeDeckAddDialog();
    expect(deckAddUi.open).toBe(false);
  });

  it("clears active state when removing ephemeral columns", () => {
    const profile = openProfileColumn("did:plc:alice");
    expect(profile).not.toBeNull();
    expect(deckUi.activeColumnId).toBe(profile);

    removeEphemeralColumns();
    expect(deckUi.focusColumnId).toBeNull();
    expect(deckUi.activeColumnId).toBeNull();
  });

  it("creates, renames, switches, and deletes named workspaces", () => {
    const first = deck.activeWorkspaceId;
    const second = createWorkspace("  News  ");

    expect(deck.activeWorkspaceId).toBe(second);
    expect(deck.workspaces).toHaveLength(2);
    expect(deck.workspaces.find((item) => item.id === second)?.name).toBe(
      "News",
    );

    renameWorkspace(second, "Daily");
    addColumn("media");
    expect(deck.columns.some((column) => column.kind === "media")).toBe(true);

    expect(switchWorkspace(first)).toBe(true);
    expect(deck.activeWorkspaceId).toBe(first);
    expect(deck.columns.some((column) => column.kind === "media")).toBe(false);

    initDeck();
    expect(deck.workspaces.map((item) => item.name)).toEqual(["", "Daily"]);

    expect(switchWorkspace(second)).toBe(true);
    expect(deck.columns.some((column) => column.kind === "media")).toBe(true);

    expect(deleteWorkspace(second)).toBe(true);
    expect(deck.workspaces).toHaveLength(1);
    expect(deleteWorkspace(first)).toBe(false);
  });

  it("persists the deck tile display mode", () => {
    setDeckDisplayMode("tiles");
    expect(deckDisplay.mode).toBe("tiles");
    initDeck();
    expect(deckDisplay.mode).toBe("tiles");
    setDeckDisplayMode("columns");
  });
});
