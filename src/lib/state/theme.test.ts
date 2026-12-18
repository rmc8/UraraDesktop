import { beforeEach, describe, expect, it } from "vitest";
import {
  ACCENT_IDS,
  ACCENT_PALETTES,
  accentPalette,
  clampFontScale,
  initTheme,
  setAccentColor,
  setFontScale,
  setThemePreference,
  theme,
} from "$lib/state/theme.svelte";

describe("theme settings", () => {
  beforeEach(() => {
    localStorage.clear();
    initTheme();
  });

  it("clamps font scale to the supported range", () => {
    expect(clampFontScale(0.5)).toBe(0.85);
    expect(clampFontScale(1.1)).toBe(1.1);
    expect(clampFontScale(2)).toBe(1.3);
    expect(clampFontScale(Number.NaN)).toBe(1);
  });

  it("defines complete light and dark palettes for every accent", () => {
    expect(new Set(ACCENT_IDS).size).toBe(ACCENT_IDS.length);
    for (const id of ACCENT_IDS) {
      for (const target of ["light", "dark"] as const) {
        const colors = accentPalette(id, target);
        expect(colors).toBe(ACCENT_PALETTES[id][target]);
        expect(colors.primary).toMatch(/^#[0-9a-f]{6}$/);
        expect(colors.onPrimary).toMatch(/^#[0-9a-f]{6}$/);
        expect(colors.container).toMatch(/^#[0-9a-f]{6}$/);
        expect(colors.onContainer).toMatch(/^#[0-9a-f]{6}$/);
      }
    }
  });

  it("applies theme preference, accent vars, and font scale", () => {
    const root = document.documentElement;

    setThemePreference("dark");
    setAccentColor("dark", "blue");
    expect(theme.mode).toBe("dark");
    expect(root.dataset.theme).toBe("dark");
    expect(root.style.getPropertyValue("--u-brand")).toBe("#8cc0e6");
    expect(root.style.getPropertyValue("--u-brand-ink")).toBe("#0d2e45");

    setThemePreference("light");
    setAccentColor("light", "blue");
    expect(root.dataset.theme).toBe("light");
    expect(root.style.getPropertyValue("--u-brand")).toBe("#1b5e8a");
    expect(root.style.getPropertyValue("--u-brand-soft")).toBe("#d8e8f5");

    setFontScale(1.2);
    expect(theme.fontScale).toBe(1.2);
    expect(root.style.getPropertyValue("--u-font-scale")).toBe("1.2");

    setFontScale(0.1);
    expect(theme.fontScale).toBe(0.85);
    expect(localStorage.getItem("urara-desktop.fontScale")).toBe("0.85");
  });
});
