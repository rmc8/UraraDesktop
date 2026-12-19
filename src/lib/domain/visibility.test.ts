import { describe, expect, it } from "vitest";
import { isRendered } from "$lib/domain/visibility";

describe("isRendered", () => {
  it("returns false for missing or hidden elements", () => {
    expect(isRendered(null)).toBe(false);
    const hidden = document.createElement("div");
    hidden.style.visibility = "hidden";
    document.body.append(hidden);
    expect(isRendered(hidden)).toBe(false);
    const removed = document.createElement("div");
    removed.style.display = "none";
    document.body.append(removed);
    expect(isRendered(removed)).toBe(false);
    hidden.remove();
    removed.remove();
  });

  it("returns true for a normal element", () => {
    const visible = document.createElement("div");
    expect(isRendered(visible)).toBe(true);
  });
});
