import { describe, expect, it } from "vitest";
import { insertionIndex } from "$lib/state/deckDrag.svelte";

describe("insertionIndex", () => {
  const centers = [150, 490, 830];

  it("counts columns whose center is left of the pointer", () => {
    expect(insertionIndex(centers, 0)).toBe(0);
    expect(insertionIndex(centers, 149)).toBe(0);
    expect(insertionIndex(centers, 150)).toBe(0);
    expect(insertionIndex(centers, 151)).toBe(1);
    expect(insertionIndex(centers, 600)).toBe(2);
    expect(insertionIndex(centers, 2000)).toBe(3);
  });

  it("returns zero for an empty column list", () => {
    expect(insertionIndex([], 300)).toBe(0);
  });
});
