import {
  ensureColumn,
  openProfileColumn,
  openThreadColumn,
} from "$lib/deck.svelte";
import { layout } from "$lib/layout.svelte";

export type AppView =
  | { kind: "home" }
  | { kind: "notifications" }
  | { kind: "messages" }
  | { kind: "search" }
  | { kind: "profile"; actor: string }
  | { kind: "thread"; uri: string };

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

function openDeckColumn(kind: "notifications" | "messages" | "search"): void {
  if (nav.view.kind !== "home") selectView({ kind: "home" });
  ensureColumn(kind);
}

/** Open a sidebar destination in a deck column while in deck layout. */
export function openPrimaryView(view: AppView): void {
  if (
    layout.mode === "deck" &&
    (view.kind === "notifications" ||
      view.kind === "messages" ||
      view.kind === "search")
  ) {
    openDeckColumn(view.kind);
    return;
  }
  selectView(view);
}

export function openSearchView(): void {
  if (layout.mode === "deck") {
    openDeckColumn("search");
    return;
  }
  navigate({ kind: "search" });
}

export function openMessagesView(): void {
  if (layout.mode === "deck") {
    openDeckColumn("messages");
    return;
  }
  navigate({ kind: "messages" });
}

/** Open a profile in a deck column when viewing the deck, else as a page. */
export function openProfileView(actor: string): void {
  if (layout.mode === "deck" && nav.view.kind === "home") {
    openProfileColumn(actor);
    return;
  }
  navigate({ kind: "profile", actor });
}

/** Open a thread in a deck column when viewing the deck, else as a page. */
export function openThreadView(uri: string): void {
  if (layout.mode === "deck" && nav.view.kind === "home") {
    openThreadColumn(uri);
    return;
  }
  navigate({ kind: "thread", uri });
}

export function goBack(): void {
  const previous = nav.stack.at(-1);
  if (!previous) return;
  nav.stack = nav.stack.slice(0, -1);
  nav.view = previous;
}
