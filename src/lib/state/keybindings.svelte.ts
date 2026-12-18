import {
  DEFAULT_KEYBINDINGS,
  KEYBINDING_ITEMS,
  bindingsConflict,
  keysForBinding,
  normalizeBinding,
  type ShortcutId,
} from "$lib/domain/keybindings";

const STORAGE_KEY = "urara-desktop.keybindings";

function readOverrides(): Partial<Record<ShortcutId, string>> {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return {};
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object") return {};
    const data = parsed as Record<string, unknown>;
    const overrides: Partial<Record<ShortcutId, string>> = {};
    for (const item of KEYBINDING_ITEMS) {
      const value = data[item.id];
      if (typeof value !== "string") continue;
      const normalized = normalizeBinding(value);
      if (normalized) overrides[item.id] = normalized;
    }
    return overrides;
  } catch {
    return {};
  }
}

function persist(): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(keybindingsState.overrides));
  } catch {
    // storage may be unavailable in private contexts
  }
}

export const keybindingsState = $state<{
  overrides: Partial<Record<ShortcutId, string>>;
}>({ overrides: readOverrides() });

export function bindingFor(id: ShortcutId): string {
  return keybindingsState.overrides[id] ?? DEFAULT_KEYBINDINGS[id];
}

export function bindingKeys(id: ShortcutId): string[] {
  return keysForBinding(bindingFor(id));
}

export type SetBindingResult =
  | { ok: true }
  | { ok: false; reason: "invalid" | "conflict" };

export function setKeybinding(
  id: ShortcutId,
  rawBinding: string,
): SetBindingResult {
  const normalized = normalizeBinding(rawBinding);
  if (!normalized) return { ok: false, reason: "invalid" };
  for (const item of KEYBINDING_ITEMS) {
    if (item.id === id) continue;
    if (bindingsConflict(normalized, bindingFor(item.id))) {
      return { ok: false, reason: "conflict" };
    }
  }
  const overrides = { ...keybindingsState.overrides };
  if (normalized === DEFAULT_KEYBINDINGS[id]) delete overrides[id];
  else overrides[id] = normalized;
  keybindingsState.overrides = overrides;
  persist();
  return { ok: true };
}

export function resetKeybinding(id: ShortcutId): void {
  const overrides = { ...keybindingsState.overrides };
  delete overrides[id];
  keybindingsState.overrides = overrides;
  persist();
}

export function resetAllKeybindings(): void {
  keybindingsState.overrides = {};
  persist();
}
