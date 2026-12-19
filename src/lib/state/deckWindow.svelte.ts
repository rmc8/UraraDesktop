export type DeckWindowView =
  | { kind: "profile"; actor: string }
  | { kind: "thread"; uri: string };

export const deckWindow = $state<{
  view: DeckWindowView | null;
  stack: DeckWindowView[];
}>({
  view: null,
  stack: [],
});

function sameView(a: DeckWindowView | null, b: DeckWindowView): boolean {
  if (!a || a.kind !== b.kind) return false;
  if (a.kind === "profile" && b.kind === "profile") return a.actor === b.actor;
  if (a.kind === "thread" && b.kind === "thread") return a.uri === b.uri;
  return false;
}

function openWindowView(next: DeckWindowView): void {
  const current = deckWindow.view;
  if (sameView(current, next)) return;
  deckWindow.stack = current ? [...deckWindow.stack, current] : [];
  deckWindow.view = next;
}

/** Open a profile in the large deck overlay window. */
export function openDeckProfileWindow(actor: string): void {
  const value = actor.trim();
  if (!value) return;
  openWindowView({ kind: "profile", actor: value });
}

/** Open a post thread in the large deck overlay window. */
export function openDeckThreadWindow(uri: string): void {
  const value = uri.trim();
  if (!value) return;
  openWindowView({ kind: "thread", uri: value });
}

/** Return to the previous overlay view, or close the window when empty. */
export function backDeckWindow(): void {
  const previous = deckWindow.stack.at(-1);
  if (!previous) {
    closeDeckWindow();
    return;
  }
  deckWindow.stack = deckWindow.stack.slice(0, -1);
  deckWindow.view = previous;
}

export function closeDeckWindow(): void {
  deckWindow.view = null;
  deckWindow.stack = [];
}
