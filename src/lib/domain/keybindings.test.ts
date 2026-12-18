import { describe, expect, it } from "vitest";
import {
  bindingsConflict,
  chordFromKeyboardEvent,
  DEFAULT_KEYBINDINGS,
  isModifierBinding,
  keysForBinding,
  normalizeBinding,
  normalizeChord,
} from "$lib/domain/keybindings";

describe("keybindings", () => {
  it("normalizes chords and bindings", () => {
    expect(normalizeChord("Shift+Mod+P")).toBe("mod+shift+p");
    expect(normalizeChord("ctrl+k")).toBe("mod+k");
    expect(normalizeChord("meta")).toBeNull();
    expect(normalizeBinding("  G   H ")).toBe("g h");
    expect(normalizeBinding("a b c")).toBeNull();
    expect(normalizeBinding("")).toBeNull();
  });

  it("formats keycaps", () => {
    expect(keysForBinding("mod+k")).toEqual(["⌘", "K"]);
    expect(keysForBinding("g h")).toEqual(["G", "H"]);
    expect(keysForBinding("?")) .toEqual(["?"]);
    expect(Object.keys(DEFAULT_KEYBINDINGS).length).toBeGreaterThan(5);
  });

  it("maps keyboard events to canonical chords", () => {
    const event = (init: KeyboardEventInit) =>
      new KeyboardEvent("keydown", init);
    expect(chordFromKeyboardEvent(event({ key: "k", metaKey: true }))).toBe(
      "mod+k",
    );
    expect(chordFromKeyboardEvent(event({ key: "P", shiftKey: true, metaKey: true }))).toBe(
      "mod+shift+p",
    );
    expect(chordFromKeyboardEvent(event({ key: "?", shiftKey: true }))).toBe(
      "?",
    );
    expect(chordFromKeyboardEvent(event({ key: "Meta" }))).toBe("");
    expect(chordFromKeyboardEvent(event({ key: " " }))).toBe("space");
  });

  it("detects modifier bindings and conflicts", () => {
    expect(isModifierBinding("mod+k")).toBe(true);
    expect(isModifierBinding("g h")).toBe(false);
    expect(bindingsConflict("g h", "g n")).toBe(false);
    expect(bindingsConflict("g", "g h")).toBe(true);
    expect(bindingsConflict("j", "k")).toBe(false);
  });
});
