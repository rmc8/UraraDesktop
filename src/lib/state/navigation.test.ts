import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { deckUi } from "$lib/state/deckUi.svelte";
import { deck, initDeck, removeEphemeralColumns } from "$lib/state/deck.svelte";
import {
  closeDeckWindow,
  deckWindow,
} from "$lib/state/deckWindow.svelte";
import { setLocalPref } from "$lib/state/localPrefs.svelte";
import { setLayout } from "$lib/state/layout.svelte";
import {
  activePrimaryNav,
  focusDeckColumn,
  goBack,
  nav,
  navigate,
  openMessagesView,
  openFeedView,
  openPrimaryView,
  openProfileView,
  openSearchView,
  openThreadView,
  openTopicView,
  selectView,
  switchLayout,
} from "$lib/state/navigation.svelte";

describe("navigation", () => {
  beforeEach(() => {
    localStorage.clear();
    setLocalPref("openInDeckDirectly", false);
    closeDeckWindow();
    initDeck();
    setLayout("single");
    selectView({ kind: "home" });
  });

  afterEach(() => {
    closeDeckWindow();
    removeEphemeralColumns();
    setLayout("single");
    setLocalPref("openInDeckDirectly", false);
    localStorage.clear();
  });

  it("pushes a view and returns on goBack", () => {
    selectView({ kind: "home" });
    navigate({ kind: "profile", actor: "did:plc:alice" });
    navigate({ kind: "profile", actor: "did:plc:bob" });

    expect(nav.view).toEqual({ kind: "profile", actor: "did:plc:bob" });
    expect(nav.stack).toHaveLength(2);

    goBack();
    expect(nav.view).toEqual({ kind: "profile", actor: "did:plc:alice" });
    goBack();
    expect(nav.view).toEqual({ kind: "home" });
    goBack();
    expect(nav.view).toEqual({ kind: "home" });
  });

  it("ignores duplicate navigation to the current view", () => {
    navigate({ kind: "notifications" });
    navigate({ kind: "notifications" });

    expect(nav.stack).toEqual([{ kind: "home" }]);
  });

  it("opens profiles in the deck window by default and columns when direct open is enabled", () => {
    setLayout("deck");
    openProfileView("did:plc:alice");
    expect(nav.view).toEqual({ kind: "home" });
    expect(deckWindow.view).toEqual({
      kind: "profile",
      actor: "did:plc:alice",
    });
    expect(deck.columns.some((column) => column.kind === "profile")).toBe(
      false,
    );

    closeDeckWindow();
    setLocalPref("openInDeckDirectly", true);
    openProfileView("did:plc:alice");
    expect(deckWindow.view).toBeNull();
    expect(deck.columns.at(-1)).toMatchObject({
      kind: "profile",
      target: "did:plc:alice",
    });

    selectView({ kind: "search" });
    openProfileView("did:plc:bob");
    expect(nav.view).toEqual({ kind: "profile", actor: "did:plc:bob" });

    setLayout("single");
    selectView({ kind: "home" });
    openProfileView("did:plc:bob");
    expect(nav.view).toEqual({ kind: "profile", actor: "did:plc:bob" });
  });

  it("opens topics as deck columns in deck layout", () => {
    setLayout("deck");
    const id = openTopicView("#urara");
    expect(id).toEqual(expect.any(String));
    expect(nav.view).toEqual({ kind: "home" });
    expect(deck.columns.at(-1)).toMatchObject({
      id,
      kind: "topic",
      target: "#urara",
    });
    expect(openTopicView("#urara")).toBe(id);
    expect(deck.columns.filter((column) => column.kind === "topic")).toHaveLength(1);

    setLayout("single");
    expect(openTopicView("#urara")).toBeNull();
    expect(nav.view).toEqual({ kind: "topic", topic: "#urara" });
  });

  it("opens threads in the deck window by default and columns when direct open is enabled", () => {
    const threadUri = "at://did:plc:alice/app.bsky.feed.post/1";
    setLayout("deck");
    openThreadView(threadUri);
    expect(nav.view).toEqual({ kind: "home" });
    expect(deckWindow.view).toEqual({ kind: "thread", uri: threadUri });
    expect(deck.columns.some((column) => column.kind === "thread")).toBe(
      false,
    );

    closeDeckWindow();
    setLocalPref("openInDeckDirectly", true);
    openThreadView(threadUri);
    expect(deckWindow.view).toBeNull();
    expect(deck.columns.at(-1)).toMatchObject({
      kind: "thread",
      target: threadUri,
    });

    setLayout("single");
    openThreadView(threadUri);
    expect(nav.view).toEqual({ kind: "thread", uri: threadUri });
  });

  it("opens utility destinations as deck columns in deck layout", () => {
    setLayout("deck");
    openPrimaryView({ kind: "notifications" });
    expect(nav.view).toEqual({ kind: "home" });
    expect(deck.columns.map((column) => column.kind)).toContain(
      "notifications",
    );
    expect(activePrimaryNav()).toBe("notifications");

    const searchId = openSearchView();
    expect(searchId).toEqual(expect.any(String));
    expect(deck.columns.map((column) => column.kind)).toContain("search");
    expect(activePrimaryNav()).toBe("search");

    openMessagesView();
    expect(nav.view).toEqual({ kind: "home" });
    expect(deck.columns.map((column) => column.kind)).toContain("messages");
    expect(activePrimaryNav()).toBe("messages");

    openPrimaryView({ kind: "home" });
    expect(activePrimaryNav()).toBe("home");
    expect(deckUi.focusColumnId).toBe(deck.columns[0]?.id);

    setLayout("single");
    expect(openSearchView()).toBeNull();
    expect(nav.view).toEqual({ kind: "search" });
    expect(activePrimaryNav()).toBe("search");
  });

  it("focuses a deck column from the sidebar and returns to the deck", () => {
    setLayout("deck");
    selectView({ kind: "profile", actor: "did:plc:alice" });
    const target = deck.columns.find(
      (column) => column.kind === "discover",
    );
    expect(target).toBeTruthy();

    focusDeckColumn(target!.id);

    expect(nav.view).toEqual({ kind: "home" });
    expect(deckUi.focusColumnId).toBe(target!.id);
    expect(deckUi.activeColumnId).toBe(target!.id);
    expect(activePrimaryNav()).toBe("home");
  });

  it("maps focused deck columns to the sidebar item", () => {
    setLayout("deck");
    selectView({ kind: "home" });
    expect(activePrimaryNav()).toBe("home");

    deckUi.activeColumnId = "notifications-id";
    expect(activePrimaryNav()).toBe("home");

    openPrimaryView({ kind: "notifications" });
    const column = deck.columns.find((item) => item.kind === "notifications");
    expect(column).toBeTruthy();
    deckUi.activeColumnId = column?.id ?? null;
    expect(activePrimaryNav()).toBe("notifications");

    const feed = deck.columns.find((item) => item.kind === "following");
    deckUi.activeColumnId = feed?.id ?? null;
    expect(activePrimaryNav()).toBe("home");
  });

  it("carries single-layout views into deck columns when switching to deck", () => {
    selectView({ kind: "notifications" });
    switchLayout("deck");
    expect(nav.view).toEqual({ kind: "home" });
    expect(deck.columns.map((column) => column.kind)).toContain(
      "notifications",
    );
    expect(activePrimaryNav()).toBe("notifications");

    switchLayout("single");
    selectView({ kind: "profile", actor: "did:plc:alice" });
    switchLayout("deck");
    expect(nav.view).toEqual({ kind: "home" });
    expect(deck.columns.at(-1)).toMatchObject({
      kind: "profile",
      target: "did:plc:alice",
    });
  });

  it("clears history for top-level navigation", () => {
    navigate({ kind: "profile", actor: "did:plc:alice" });
    selectView({ kind: "search" });

    expect(nav.view).toEqual({ kind: "search" });
    expect(nav.stack).toEqual([]);
  });

  it("opens explored feeds as single pages and deck columns", () => {
    const uri = "at://did:plc:alice/app.bsky.feed.generator/tech";
    openFeedView({ kind: "feed", uri }, "Tech");
    expect(nav.view).toEqual({
      kind: "feed",
      feed: { kind: "feed", uri },
      title: "Tech",
    });

    setLayout("deck");
    openFeedView({ kind: "feed", uri }, "Tech");
    expect(nav.view).toEqual({ kind: "home" });
    expect(deck.columns.at(-1)).toMatchObject({
      kind: "feed",
      target: uri,
      title: "Tech",
    });
  });
});
