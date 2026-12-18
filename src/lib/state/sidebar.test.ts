import { beforeEach, describe, expect, it } from "vitest";
import { initSidebar, sidebar, toggleSidebar } from "$lib/state/sidebar.svelte";

describe("sidebar collapse state", () => {
  beforeEach(() => {
    localStorage.clear();
    initSidebar();
  });

  it("defaults to expanded", () => {
    expect(sidebar.collapsed).toBe(false);
  });

  it("persists and restores collapsed state", () => {
    toggleSidebar();
    expect(sidebar.collapsed).toBe(true);
    expect(localStorage.getItem("urara-desktop.sidebar")).toBe("collapsed");

    initSidebar();
    expect(sidebar.collapsed).toBe(true);

    toggleSidebar();
    expect(sidebar.collapsed).toBe(false);
    expect(localStorage.getItem("urara-desktop.sidebar")).toBe("expanded");
  });
});
