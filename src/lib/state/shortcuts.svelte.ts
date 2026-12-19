import { tick } from "svelte";
import {
  KEYBINDING_ITEMS,
  chordFromKeyboardEvent,
  keysForBinding,
  type ShortcutId,
} from "$lib/domain/keybindings";
import { openCommandPalette } from "$lib/state/commandPalette.svelte";
import { openComposer } from "$lib/state/compose.svelte";
import { deck } from "$lib/state/deck.svelte";
import { deckUi } from "$lib/state/deckUi.svelte";
import { bindingFor } from "$lib/state/keybindings.svelte";
import { localPrefs, setLocalPref } from "$lib/state/localPrefs.svelte";
import { isRendered } from "$lib/domain/visibility";
import { layout } from "$lib/state/layout.svelte";
import { postFocus, setPostFocus } from "$lib/state/postFocus.svelte";
import { openSettings } from "$lib/state/settings.svelte";
import {
  focusDeckColumn,
  openPrimaryView,
  openSearchView,
} from "$lib/state/navigation.svelte";

export interface ShortcutItem {
  id: ShortcutId;
  keys: string[];
  labelKey: string;
  deckOnly?: boolean;
}

export function visibleShortcuts(): ShortcutItem[] {
  return KEYBINDING_ITEMS.filter(
    (item) => !item.deckOnly || layout.mode === "deck",
  ).map((item) => ({
    id: item.id,
    keys: keysForBinding(bindingFor(item.id)),
    labelKey: item.labelKey,
    deckOnly: item.deckOnly,
  }));
}

export const shortcutsUi = $state<{ open: boolean }>({ open: false });

export function openShortcutsDialog(): void {
  shortcutsUi.open = true;
}

export function closeShortcutsDialog(): void {
  shortcutsUi.open = false;
}

let listenerAttached = false;
let pendingPrefix = "";
let pendingTimer: ReturnType<typeof setTimeout> | null = null;

function clearPendingPrefix(): void {
  pendingPrefix = "";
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
    const node = [
      ...document.querySelectorAll<HTMLElement>("[data-column-id]"),
    ].find(
      (item) =>
        item.dataset.columnId === deckUi.activeColumnId && isRendered(item),
    );
    if (node) return node;
  }
  const main = [...document.querySelectorAll<HTMLElement>("main")].find(
    isRendered,
  );
  return main ?? document.body;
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

function runShortcut(id: ShortcutId): void {
  switch (id) {
    case "search":
      void openSearchAndFocus();
      break;
    case "commandPalette":
      openCommandPalette();
      break;
    case "settings":
      openSettings();
      break;
    case "compose":
      openComposer();
      break;
    case "home":
      openPrimaryView({ kind: "home" });
      break;
    case "notifications":
      openPrimaryView({ kind: "notifications" });
      break;
    case "messages":
      openPrimaryView({ kind: "messages" });
      break;
    case "postNext":
      movePostFocus(1);
      break;
    case "postPrev":
      movePostFocus(-1);
      break;
    case "shortcutsHelp":
      openShortcutsDialog();
      break;
    case "toggleZen":
      setLocalPref("zenMode", !localPrefs.zenMode);
      break;
  }
}

function hasModifierChord(chord: string): boolean {
  return chord
    .split(" ")
    .some((part) =>
      part
        .split("+")
        .slice(0, -1)
        .some((token) => token === "mod" || token === "alt"),
    );
}

function handleKeydown(event: KeyboardEvent): void {
  if (event.defaultPrevented || event.isComposing) return;
  const chord = chordFromKeyboardEvent(event);
  if (!chord) return;
  const plain = !hasModifierChord(chord);
  if (plain && (isEditable(event.target) || dialogOpen())) {
    clearPendingPrefix();
    return;
  }
  const sequence = pendingPrefix ? `${pendingPrefix} ${chord}` : chord;
  const items = KEYBINDING_ITEMS.map((item) => ({
    id: item.id,
    binding: bindingFor(item.id),
  }));
  const exact = items.find((item) => item.binding === sequence);
  if (exact) {
    event.preventDefault();
    clearPendingPrefix();
    runShortcut(exact.id);
    return;
  }
  if (pendingPrefix) clearPendingPrefix();
  if (!plain) return;
  const starter = items.find((item) => item.binding.startsWith(`${chord} `));
  if (starter) {
    pendingPrefix = chord;
    pendingTimer = setTimeout(() => {
      pendingPrefix = "";
      pendingTimer = null;
    }, 1200);
    return;
  }

  const key = event.key;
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
    clearPendingPrefix();
  };
}
