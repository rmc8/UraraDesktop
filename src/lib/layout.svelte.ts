export type LayoutMode = "single" | "deck";

const STORAGE_KEY = "urara-desktop.layout";

export const layout = $state<{ mode: LayoutMode }>({ mode: "single" });

function isLayoutMode(value: string): value is LayoutMode {
  return value === "single" || value === "deck";
}

export function initLayout() {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved && isLayoutMode(saved)) {
      layout.mode = saved;
      return;
    }
  } catch {
    // storage may be unavailable in private contexts
  }
  layout.mode = "single";
}

export function setLayout(mode: LayoutMode) {
  layout.mode = mode;
  try {
    localStorage.setItem(STORAGE_KEY, mode);
  } catch {
    // storage may be unavailable in private contexts
  }
}
