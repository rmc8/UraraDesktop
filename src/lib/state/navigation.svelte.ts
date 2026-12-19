import { isDeckFeedColumn } from "$lib/domain/deckModel";
import type { TimelineFeed } from "$lib/domain/timelineFeed";
import {
  deck,
  ensureColumn,
  ensureTargetColumn,
  openProfileColumn,
  openThreadColumn,
  openTopicColumn,
} from "$lib/state/deck.svelte";
import {
  closeDeckWindow,
  openDeckProfileWindow,
  openDeckThreadWindow,
} from "$lib/state/deckWindow.svelte";
import { deckUi, focusColumn } from "$lib/state/deckUi.svelte";
import { localPrefs } from "$lib/state/localPrefs.svelte";
import { layout, setLayout, type LayoutMode } from "$lib/state/layout.svelte";
import { singleView } from "$lib/state/singleView.svelte";

export type AppView =
  | { kind: "home" }
  | { kind: "notifications" }
  | { kind: "messages" }
  | { kind: "search" }
  | { kind: "profile"; actor: string }
  | { kind: "thread"; uri: string }
  | { kind: "feed"; feed: TimelineFeed; title: string }
  | { kind: "starterPack"; uri: string }
  | { kind: "explore" }
  | { kind: "explorer" }
  | { kind: "topic"; topic: string }
  | { kind: "atmosphere" };

export type PrimaryNavId = "home" | "search" | "notifications" | "messages";

export const nav = $state<{ view: AppView; stack: AppView[] }>({
  view: { kind: "home" },
  stack: [],
});

function sameView(a: AppView, b: AppView): boolean {
  if (a.kind !== b.kind) return false;
  if (a.kind === "profile" && b.kind === "profile") {
    return a.actor === b.actor;
  }
  if (a.kind === "thread" && b.kind === "thread") return a.uri === b.uri;
  if (a.kind === "feed" && b.kind === "feed") {
    return JSON.stringify(a.feed) === JSON.stringify(b.feed);
  }
  if (a.kind === "starterPack" && b.kind === "starterPack") {
    return a.uri === b.uri;
  }
  if (a.kind === "topic" && b.kind === "topic") return a.topic === b.topic;
  return true;
}

export function navigate(view: AppView): void {
  if (sameView(nav.view, view)) return;
  nav.stack = [...nav.stack, nav.view];
  nav.view = view;
}

export function selectView(view: AppView): void {
  nav.stack = [];
  nav.view = view;
}

function openDeckColumn(
  kind: "notifications" | "messages" | "search",
): string | null {
  closeDeckWindow();
  if (nav.view.kind !== "home") selectView({ kind: "home" });
  return ensureColumn(kind);
}

/** Open a sidebar destination in a deck column while in deck layout. */
export function openPrimaryView(view: AppView): void {
  if (layout.mode === "deck") {
    if (view.kind === "home") {
      closeDeckWindow();
      selectView(view);
      deckUi.activeColumnId = null;
      const firstHome = deck.columns.find(
        (column) =>
          isDeckFeedColumn(column) ||
          column.kind === "profile" ||
          column.kind === "thread",
      );
      if (firstHome) deckUi.focusColumnId = firstHome.id;
      return;
    }
    if (
      view.kind === "notifications" ||
      view.kind === "messages" ||
      view.kind === "search"
    ) {
      openDeckColumn(view.kind);
      return;
    }
  }
  selectView(view);
}

/** Reveal a deck column from the sidebar and return to the deck view. */
export function focusDeckColumn(columnId: string): void {
  if (layout.mode !== "deck") return;
  if (nav.view.kind !== "home") selectView({ kind: "home" });
  focusColumn(columnId);
}

/** Which sidebar item should read as active for the current view. */
export function activePrimaryNav(): PrimaryNavId | null {
  if (layout.mode === "deck" && nav.view.kind === "home") {
    const active = deckUi.activeColumnId;
    const column = active
      ? deck.columns.find((item) => item.id === active)
      : undefined;
    if (
      column?.kind === "notifications" ||
      column?.kind === "messages" ||
      column?.kind === "search"
    ) {
      return column.kind;
    }
    return "home";
  }
  if (nav.view.kind === "home") return "home";
  if (
    nav.view.kind === "notifications" ||
    nav.view.kind === "messages" ||
    nav.view.kind === "search"
  ) {
    return nav.view.kind;
  }
  return null;
}

/** Switch layouts, carrying single-layout pages into deck columns. */
export function switchLayout(mode: LayoutMode): void {
  if (layout.mode === mode) return;
  const previous = nav.view;
  setLayout(mode);
  if (mode !== "deck") {
    closeDeckWindow();
    return;
  }
  if (
    previous.kind === "notifications" ||
    previous.kind === "messages" ||
    previous.kind === "search"
  ) {
    openDeckColumn(previous.kind);
    return;
  }
  if (previous.kind === "profile") {
    selectView({ kind: "home" });
    openProfileColumn(previous.actor);
    return;
  }
  if (previous.kind === "thread") {
    selectView({ kind: "home" });
    openThreadColumn(previous.uri);
    return;
  }
  if (previous.kind === "topic") {
    selectView({ kind: "home" });
    openTopicColumn(previous.topic);
    return;
  }
  if (previous.kind === "feed") {
    selectView({ kind: "home" });
  }
  if (previous.kind === "starterPack" || previous.kind === "explore") {
    selectView({ kind: "home" });
  }
}

/** Open a hashtag/topic column in deck layout, else a page with top/latest tabs. */
export function openTopicView(topic: string): string | null {
  const value = topic.trim();
  if (!value) return null;
  if (layout.mode === "deck") {
    closeDeckWindow();
    if (nav.view.kind !== "home") selectView({ kind: "home" });
    return openTopicColumn(value);
  }
  navigate({ kind: "topic", topic: value });
  return null;
}

export function openAtmosphereView(): void {
  navigate({ kind: "atmosphere" });
}

export function openSearchView(): string | null {
  if (layout.mode === "deck") {
    return openDeckColumn("search");
  }
  navigate({ kind: "search" });
  return null;
}

export function openMessagesView(): void {
  if (layout.mode === "deck") {
    openDeckColumn("messages");
    return;
  }
  navigate({ kind: "messages" });
}

/** Open a profile in the deck window or column when viewing the deck, else as a page. */
export function openProfileView(actor: string): void {
  const value = actor.trim();
  if (!value) return;
  if (layout.mode === "deck" && nav.view.kind === "home") {
    if (localPrefs.openInDeckDirectly) {
      openProfileColumn(value);
    } else {
      openDeckProfileWindow(value);
    }
    return;
  }
  navigate({ kind: "profile", actor: value });
}

/** Open a thread in the deck window or column when viewing the deck, else as a page. */
export function openThreadView(uri: string): void {
  const value = uri.trim();
  if (!value) return;
  if (layout.mode === "deck" && nav.view.kind === "home") {
    if (localPrefs.openInDeckDirectly) {
      openThreadColumn(value);
    } else {
      openDeckThreadWindow(value);
    }
    return;
  }
  navigate({ kind: "thread", uri: value });
}

/** Open an arbitrary timeline feed as a page, or as a deck column in deck layout. */
export function openFeedView(feed: TimelineFeed, title: string): void {
  if (layout.mode === "deck") {
    closeDeckWindow();
    if (nav.view.kind !== "home") selectView({ kind: "home" });
    switch (feed.kind) {
      case "feed":
        ensureTargetColumn("feed", feed.uri, title);
        return;
      case "list":
        ensureTargetColumn("list", feed.uri, title);
        return;
      case "author":
        ensureTargetColumn("author", feed.actor, title);
        return;
      case "bookmarks":
        ensureColumn("bookmarks");
        return;
      case "video":
        ensureColumn("videos");
        return;
      case "likes":
      case "media":
      case "replies":
      case "reposts":
        if (feed.actor) {
          const columnKind =
            feed.kind === "likes"
              ? "author-likes"
              : feed.kind === "media"
                ? "author-media"
                : feed.kind === "replies"
                  ? "author-replies"
                  : "author-reposts";
          ensureTargetColumn(columnKind, feed.actor, title);
          return;
        }
        ensureColumn(feed.kind);
        return;
      case "following":
      case "discover":
        singleView.feed = feed.kind;
        selectView({ kind: "home" });
        return;
    }
  }
  navigate({ kind: "feed", feed, title });
}

export function goBack(): void {
  const previous = nav.stack.at(-1);
  if (!previous) return;
  nav.stack = nav.stack.slice(0, -1);
  nav.view = previous;
}
