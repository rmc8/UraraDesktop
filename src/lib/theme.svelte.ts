export type ThemeMode = "light" | "dark";

export const theme = $state<{ mode: ThemeMode }>({ mode: "light" });

function apply(mode: ThemeMode) {
  theme.mode = mode;
  if (typeof document !== "undefined") {
    document.documentElement.dataset.theme = mode;
  }
  try {
    localStorage.setItem("urara-desktop.theme", mode);
  } catch {
    // storage may be unavailable in private contexts
  }
}

export function initTheme() {
  const saved = localStorage.getItem("urara-desktop.theme");
  const preferred =
    saved === "light" || saved === "dark"
      ? saved
      : window.matchMedia("(prefers-color-scheme: dark)").matches
        ? "dark"
        : "light";
  apply(preferred);
}

export function toggleTheme() {
  apply(theme.mode === "dark" ? "light" : "dark");
}
