import { tick } from "svelte";
import { openCommandPalette } from "$lib/state/commandPalette.svelte";
import { openComposer } from "$lib/state/compose.svelte";
import { deck } from "$lib/state/deck.svelte";
import { deckUi } from "$lib/state/deckUi.svelte";
import { layout } from "$lib/state/layout.svelte";
import { postFocus, setPostFocus } from "$lib/state/postFocus.svelte";
import { openSettings } from "$lib/state/settings.svelte";
import {
  focusDeckColumn,
  openPrimaryView,
  openSearchView,
} from "$lib/state/navigation.svelte";

export interface ShortcutItem {
  keys: string[];
  labelKey: string;
  deckOnly?: boolean;
}

export const shortcutItems: ShortcutItem[] = [
  { keys: ["⌘", "K"], labelKey: "shortcuts.search" },
  { keys: ["⌘", "⇧", "P"], labelKey: "shortcuts.commandPalette" },
  { keys: ["⌘", ","], labelKey: "shortcuts.settings" },
  { keys: ["C"], labelKey: "shortcuts.compose" },
  { keys: ["G", "H"], labelKey: "shortcuts.home" },
  { keys: ["G", "N"], labelKey: "shortcuts.notifications" },
  { keys: ["G", "M"], labelKey: "shortcuts.messages" },
  {
    keys: ["1", "–", "9"],
    labelKey: "shortcuts.deckColumns",
    deckOnly: true,
  },
  {
    keys: ["[", "]"],
    labelKey: "shortcuts.deckPrevNext",
    deckOnly: true,
  },
  { keys: ["J", "K"], labelKey: "shortcuts.postNav" },
  { keys: ["?"], labelKey: "shortcuts.list" },
];

export function visibleShortcuts(): ShortcutItem[] {
  return shortcutItems.filter(
    (item) => !item.deckOnly || layout.mode === "deck",
  );
}

export const shortcutsUi = $state<{ open: boolean }>({ open: false });

export function openShortcutsDialog(): void {
  shortcutsUi.open = true;
}

export function closeShortcutsDialog(): void {
  shortcutsUi.open = false;
}

let listenerAttached = false;
let pendingG = false;
let pendingTimer: ReturnType<typeof setTimeout> | null = null;

function clearPendingG(): void {
  pendingG = false;
  if (pendingTimer !== null) {
    clearTimeout(pendingTimer);
    pendingTimer = null;
  }
}

function isEditable(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.isContentEditable) return true;
  const tag = target.tagName;
  return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
}

function dialogOpen(): boolean {
  return document.querySelector('[data-slot="dialog-content"]') !== null;
}

async function openSearchAndFocus(): Promise<void> {
  openSearchView();
  await tick();
  requestAnimationFrame(() => {
    const input = document.querySelector<HTMLInputElement>(
      "[data-search-input]",
    );
    input?.focus();
    input?.select();
  });
}

function focusColumnByOffset(delta: number): void {
  if (layout.mode !== "deck") return;
  const columns = deck.columns;
  if (columns.length === 0) return;
  const current = columns.findIndex(
    (column) => column.id === deckUi.activeColumnId,
  );
  const index =
    current < 0
      ? delta > 0
        ? 0
        : columns.length - 1
      : (current + delta + columns.length) % columns.length;
  const column = columns[index];
  if (column) focusDeckColumn(column.id);
}

function focusColumnAt(index: number): void {
  if (layout.mode !== "deck") return;
  const column = deck.columns[index];
  if (column) focusDeckColumn(column.id);
}

function postScope(): ParentNode {
  if (layout.mode === "deck" && deckUi.activeColumnId) {
    const node = document.querySelector<HTMLElement>(
      `[data-column-id="${CSS.escape(deckUi.activeColumnId)}"]`,
    );
    if (node) return node;
  }
  return document.querySelector("main") ?? document.body;
}

function movePostFocus(direction: 1 | -1): void {
  const nodes = [
    ...postScope().querySelectorAll<HTMLElement>("[data-post-id]"),
  ];
  if (nodes.length === 0) return;
  let index = nodes.findIndex((node) => node.dataset.postId === postFocus.id);
  if (index < 0) {
    if (direction > 0) {
      index = nodes.findIndex(
        (node) => node.getBoundingClientRect().bottom > 0,
      );
      if (index < 0) index = 0;
    } else {
      let last = -1;
      nodes.forEach((node, i) => {
        if (node.getBoundingClientRect().top < window.innerHeight) last = i;
      });
      index = last >= 0 ? last : nodes.length - 1;
    }
  } else {
    index = Math.min(nodes.length - 1, Math.max(0, index + direction));
  }
  const node = nodes[index];
  if (!node) return;
  setPostFocus(node.dataset.postId ?? null);
  node.scrollIntoView({ block: "nearest" });
}

function handleKeydown(event: KeyboardEvent): void {
  if (event.defaultPrevented || event.isComposing) return;
  const mod = event.metaKey || event.ctrlKey;

  if (
    mod &&
    !event.altKey &&
    !event.shiftKey &&
    event.key.toLowerCase() === "k"
  ) {
    event.preventDefault();
    clearPendingG();
    void openSearchAndFocus();
    return;
  }
  if (mod && !event.altKey && !event.shiftKey && event.key === ",") {
    event.preventDefault();
    clearPendingG();
    openSettings();
    return;
  }
  if (
    mod &&
    !event.altKey &&
    event.shiftKey &&
    event.key.toLowerCase() === "p"
  ) {
    event.preventDefault();
    clearPendingG();
    openCommandPalette();
    return;
  }
  if (mod || event.altKey) {
    clearPendingG();
    return;
  }
  if (isEditable(event.target) || dialogOpen()) {
    clearPendingG();
    return;
  }

  const key = event.key;
  if (pendingG) {
    clearPendingG();
    switch (key.toLowerCase()) {
      case "h":
        event.preventDefault();
        openPrimaryView({ kind: "home" });
        return;
      case "n":
        event.preventDefault();
        openPrimaryView({ kind: "notifications" });
        return;
      case "m":
        event.preventDefault();
        openPrimaryView({ kind: "messages" });
        return;
    }
  }

  if (key === "g" || key === "G") {
    if (event.repeat) return;
    pendingG = true;
    pendingTimer = setTimeout(() => {
      pendingG = false;
      pendingTimer = null;
    }, 1200);
    return;
  }
  if (key === "?") {
    event.preventDefault();
    openShortcutsDialog();
    return;
  }
  if (key === "c") {
    event.preventDefault();
    openComposer();
    return;
  }
  if (key === "j" || key === "k") {
    event.preventDefault();
    movePostFocus(key === "j" ? 1 : -1);
    return;
  }
  if (key === "[" || event.code === "BracketLeft") {
    if (layout.mode === "deck") {
      event.preventDefault();
      focusColumnByOffset(-1);
    }
    return;
  }
  if (key === "]" || event.code === "BracketRight") {
    if (layout.mode === "deck") {
      event.preventDefault();
      focusColumnByOffset(1);
    }
    return;
  }
  if (/^[1-9]$/.test(key)) {
    if (layout.mode === "deck" && deck.columns[Number(key) - 1]) {
      event.preventDefault();
      focusColumnAt(Number(key) - 1);
    }
  }
}

/** Register the global keyboard shortcuts; returns a teardown function. */
export function initShortcuts(): () => void {
  if (typeof window === "undefined" || listenerAttached) return () => {};
  window.addEventListener("keydown", handleKeydown);
  listenerAttached = true;
  return () => {
    window.removeEventListener("keydown", handleKeydown);
    listenerAttached = false;
    clearPendingG();
  };
}
