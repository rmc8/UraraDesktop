export type ShortcutId =
  | "search"
  | "commandPalette"
  | "settings"
  | "compose"
  | "home"
  | "notifications"
  | "messages"
  | "postNext"
  | "postPrev"
  | "shortcutsHelp"
  | "toggleZen";

export interface KeybindingItem {
  id: ShortcutId;
  labelKey: string;
  defaultBinding: string;
  deckOnly?: boolean;
}

export const KEYBINDING_ITEMS: KeybindingItem[] = [
  { id: "search", labelKey: "shortcuts.search", defaultBinding: "mod+k" },
  {
    id: "commandPalette",
    labelKey: "shortcuts.commandPalette",
    defaultBinding: "mod+shift+p",
  },
  { id: "settings", labelKey: "shortcuts.settings", defaultBinding: "mod+," },
  { id: "compose", labelKey: "shortcuts.compose", defaultBinding: "c" },
  { id: "home", labelKey: "shortcuts.home", defaultBinding: "g h" },
  {
    id: "notifications",
    labelKey: "shortcuts.notifications",
    defaultBinding: "g n",
  },
  { id: "messages", labelKey: "shortcuts.messages", defaultBinding: "g m" },
  { id: "postNext", labelKey: "shortcuts.postNav", defaultBinding: "j" },
  { id: "postPrev", labelKey: "shortcuts.postNav", defaultBinding: "k" },
  { id: "shortcutsHelp", labelKey: "shortcuts.list", defaultBinding: "?" },
  {
    id: "toggleZen",
    labelKey: "shortcuts.zen",
    defaultBinding: "mod+shift+z",
  },
];

export const DEFAULT_KEYBINDINGS: Record<ShortcutId, string> = Object.fromEntries(
  KEYBINDING_ITEMS.map((item) => [item.id, item.defaultBinding]),
) as Record<ShortcutId, string>;

const MODIFIER_KEYS = new Set([
  "meta",
  "control",
  "ctrl",
  "alt",
  "shift",
  "altgraph",
]);

function normalizeKey(raw: string): string {
  const key = raw.trim().toLowerCase();
  if (key === " ") return "space";
  return key;
}

/** Normalize a single chord such as `mod+shift+p`; returns null if invalid. */
export function normalizeChord(raw: string): string | null {
  const parts = raw.split("+").map((part) => part.trim().toLowerCase());
  if (parts.length === 0) return null;
  const key = normalizeKey(parts[parts.length - 1] ?? "");
  if (!key || MODIFIER_KEYS.has(key) || key.length > 16) return null;
  let mod = false;
  let alt = false;
  let shift = false;
  for (const part of parts.slice(0, -1)) {
    if (part === "mod" || part === "meta" || part === "ctrl" || part === "control") {
      mod = true;
    } else if (part === "alt" || part === "option") {
      alt = true;
    } else if (part === "shift") {
      shift = true;
    } else if (part) {
      return null;
    }
  }
  const tokens: string[] = [];
  if (mod) tokens.push("mod");
  if (alt) tokens.push("alt");
  if (shift) tokens.push("shift");
  tokens.push(key);
  return tokens.join("+");
}

/** Normalize a binding which may be a one or two chord sequence. */
export function normalizeBinding(raw: string): string | null {
  const chords = raw.trim().split(/\s+/).filter(Boolean);
  if (chords.length === 0 || chords.length > 2) return null;
  const normalized: string[] = [];
  for (const chord of chords) {
    const next = normalizeChord(chord);
    if (!next) return null;
    normalized.push(next);
  }
  return normalized.join(" ");
}

/** Canonical chord for a keyboard event, used for matching and recording. */
export function chordFromKeyboardEvent(event: KeyboardEvent): string {
  const rawKey = event.key;
  if (!rawKey || MODIFIER_KEYS.has(rawKey.toLowerCase())) return "";
  const key = rawKey === " " ? "space" : rawKey.toLowerCase();
  const mod = event.metaKey || event.ctrlKey;
  if (!mod && !event.altKey) return key;
  const tokens: string[] = [];
  if (mod) tokens.push("mod");
  if (event.altKey) tokens.push("alt");
  if (event.shiftKey) tokens.push("shift");
  tokens.push(key);
  return tokens.join("+");
}

export function isModifierBinding(binding: string): boolean {
  return binding
    .split(" ")
    .some((chord) =>
      chord
        .split("+")
        .slice(0, -1)
        .some((token) => token === "mod" || token === "alt"),
    );
}

/** Human readable keycaps for a binding such as `mod+k` or `g h`. */
export function keysForBinding(binding: string): string[] {
  const keys: string[] = [];
  for (const chord of binding.trim().split(/\s+/).filter(Boolean)) {
    for (const token of chord.split("+")) {
      if (token === "mod") keys.push("⌘");
      else if (token === "alt") keys.push("⌥");
      else if (token === "shift") keys.push("⇧");
      else if (token === "space") keys.push("Space");
      else if (token.length === 1 && /[a-z]/i.test(token)) {
        keys.push(token.toUpperCase());
      } else keys.push(token);
    }
  }
  return keys;
}

export function bindingsConflict(a: string, b: string): boolean {
  if (a === b) return true;
  return a.startsWith(`${b} `) || b.startsWith(`${a} `);
}
