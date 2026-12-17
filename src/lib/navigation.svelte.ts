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

export function goBack(): void {
  const previous = nav.stack.at(-1);
  if (!previous) return;
  nav.stack = nav.stack.slice(0, -1);
  nav.view = previous;
}
