import { openProfileColumn } from "$lib/deck.svelte";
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

/** Open a profile in a deck column when viewing the deck, else as a page. */
export function openProfileView(actor: string): void {
  if (layout.mode === "deck" && nav.view.kind === "home") {
    openProfileColumn(actor);
    return;
  }
  navigate({ kind: "profile", actor });
}

export function goBack(): void {
  const previous = nav.stack.at(-1);
  if (!previous) return;
  nav.stack = nav.stack.slice(0, -1);
  nav.view = previous;
}
