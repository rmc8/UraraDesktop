import { describe, expect, it } from "vitest";
import {
  COMPACT_LAYOUT_MAX_WIDTH,
  NARROW_LAYOUT_MAX_WIDTH,
  isCompactLayout,
  isNarrowLayout,
  sidebarCollapsedFor,
} from "./responsive";

describe("responsive layout helpers", () => {
  it("classifies compact widths around the tablet breakpoint", () => {
    expect(isCompactLayout(COMPACT_LAYOUT_MAX_WIDTH)).toBe(true);
    expect(isCompactLayout(COMPACT_LAYOUT_MAX_WIDTH + 1)).toBe(false);
  });

  it("classifies narrow widths at the lg breakpoint", () => {
    expect(isNarrowLayout(NARROW_LAYOUT_MAX_WIDTH)).toBe(true);
    expect(isNarrowLayout(NARROW_LAYOUT_MAX_WIDTH + 1)).toBe(false);
  });

  it("forces the collapsed sidebar on compact widths only", () => {
    expect(sidebarCollapsedFor(false, 1280)).toBe(false);
    expect(sidebarCollapsedFor(true, 1280)).toBe(true);
    expect(sidebarCollapsedFor(false, 1024)).toBe(true);
    expect(sidebarCollapsedFor(false, 768)).toBe(true);
  });
});
