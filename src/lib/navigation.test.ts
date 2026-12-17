import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { deck, initDeck, removeProfileColumns } from "$lib/deck.svelte";
import { setLayout } from "$lib/layout.svelte";
import {
  goBack,
  nav,
  navigate,
  openMessagesView,
  openPrimaryView,
  openProfileView,
  openSearchView,
  selectView,
} from "$lib/navigation.svelte";

describe("navigation", () => {
  beforeEach(() => {
    localStorage.clear();
    initDeck();
    setLayout("single");
    selectView({ kind: "home" });
  });

  afterEach(() => {
    removeProfileColumns();
    setLayout("single");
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

  it("opens profiles as deck columns only in deck layout on home", () => {
    setLayout("deck");
    openProfileView("did:plc:alice");
    expect(nav.view).toEqual({ kind: "home" });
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

  it("opens utility destinations as deck columns in deck layout", () => {
    setLayout("deck");
    openPrimaryView({ kind: "notifications" });
    expect(nav.view).toEqual({ kind: "home" });
    expect(deck.columns.map((column) => column.kind)).toContain(
      "notifications",
    );

    openSearchView();
    expect(deck.columns.map((column) => column.kind)).toContain("search");

    openMessagesView();
    expect(nav.view).toEqual({ kind: "home" });
    expect(deck.columns.map((column) => column.kind)).toContain("messages");

    setLayout("single");
    openSearchView();
    expect(nav.view).toEqual({ kind: "search" });
  });

  it("clears history for top-level navigation", () => {
    navigate({ kind: "profile", actor: "did:plc:alice" });
    selectView({ kind: "search" });

    expect(nav.view).toEqual({ kind: "search" });
    expect(nav.stack).toEqual([]);
  });
});
