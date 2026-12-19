export type ThemeMode = "light" | "dark";
export type ThemePreference = "system" | ThemeMode;
export type AccentTarget = ThemeMode;

export const ACCENT_IDS = [
  "urara",
  "red",
  "coral",
  "orange",
  "amber",
  "gold",
  "olive",
  "lime",
  "forest",
  "emerald",
  "mint",
  "teal",
  "cyan",
  "sky",
  "blue",
  "navy",
  "indigo",
  "violet",
  "magenta",
  "plum",
  "pink",
  "rose",
  "brown",
  "slate",
] as const;

export type AccentId = (typeof ACCENT_IDS)[number];

export interface AccentColors {
  primary: string;
  onPrimary: string;
  container: string;
  onContainer: string;
}

export type AccentPalette = Record<AccentTarget, AccentColors>;

export const ACCENT_PALETTES: Record<AccentId, AccentPalette> = {
  urara: {
    light: {
      primary: "#2b756e",
      onPrimary: "#f6fbfa",
      container: "#dcefeb",
      onContainer: "#225e58",
    },
    dark: {
      primary: "#73d2c8",
      onPrimary: "#0b1f1d",
      container: "#19312f",
      onContainer: "#9fe3da",
    },
  },
  red: {
    light: {
      primary: "#a63434",
      onPrimary: "#ffffff",
      container: "#f6dada",
      onContainer: "#3e1010",
    },
    dark: {
      primary: "#e49b9b",
      onPrimary: "#471313",
      container: "#6d2323",
      onContainer: "#f6dada",
    },
  },
  orange: {
    light: {
      primary: "#a24b1c",
      onPrimary: "#ffffff",
      container: "#f7dfd2",
      onContainer: "#3b1806",
    },
    dark: {
      primary: "#e7a47e",
      onPrimary: "#471e08",
      container: "#6b3215",
      onContainer: "#f7dfd2",
    },
  },
  amber: {
    light: {
      primary: "#965b17",
      onPrimary: "#ffffff",
      container: "#f6e3ce",
      onContainer: "#361e04",
    },
    dark: {
      primary: "#e2b078",
      onPrimary: "#422506",
      container: "#653e10",
      onContainer: "#f6e3ce",
    },
  },
  lime: {
    light: {
      primary: "#63701e",
      onPrimary: "#ffffff",
      container: "#e7efc5",
      onContainer: "#262d07",
    },
    dark: {
      primary: "#c3d47e",
      onPrimary: "#2d3609",
      container: "#495414",
      onContainer: "#e7efc5",
    },
  },
  forest: {
    light: {
      primary: "#2b6b3f",
      onPrimary: "#ffffff",
      container: "#d6ede0",
      onContainer: "#0e2e19",
    },
    dark: {
      primary: "#88cca0",
      onPrimary: "#10341c",
      container: "#205030",
      onContainer: "#d6ede0",
    },
  },
  emerald: {
    light: {
      primary: "#1d6951",
      onPrimary: "#ffffff",
      container: "#d3ece2",
      onContainer: "#0b2d22",
    },
    dark: {
      primary: "#7cc8ae",
      onPrimary: "#0c3225",
      container: "#194d3b",
      onContainer: "#d3ece2",
    },
  },
  cyan: {
    light: {
      primary: "#0e687b",
      onPrimary: "#ffffff",
      container: "#cdecf3",
      onContainer: "#062b33",
    },
    dark: {
      primary: "#76cae0",
      onPrimary: "#07323c",
      container: "#124c5b",
      onContainer: "#cdecf3",
    },
  },
  sky: {
    light: {
      primary: "#0f6b99",
      onPrimary: "#ffffff",
      container: "#d2ecfa",
      onContainer: "#062c40",
    },
    dark: {
      primary: "#7ec9ee",
      onPrimary: "#073247",
      container: "#124d6b",
      onContainer: "#d2ecfa",
    },
  },
  blue: {
    light: {
      primary: "#1b5e8a",
      onPrimary: "#ffffff",
      container: "#d8e8f5",
      onContainer: "#0c2a3e",
    },
    dark: {
      primary: "#8cc0e6",
      onPrimary: "#0d2e45",
      container: "#1a4666",
      onContainer: "#d8e8f5",
    },
  },
  indigo: {
    light: {
      primary: "#3f4e9e",
      onPrimary: "#ffffff",
      container: "#e0e4f7",
      onContainer: "#161e4a",
    },
    dark: {
      primary: "#afb9ec",
      onPrimary: "#1b2459",
      container: "#2e3a78",
      onContainer: "#e0e4f7",
    },
  },
  violet: {
    light: {
      primary: "#583fa1",
      onPrimary: "#ffffff",
      container: "#e4ddf6",
      onContainer: "#1e1342",
    },
    dark: {
      primary: "#b7a2f2",
      onPrimary: "#25184f",
      container: "#402d7a",
      onContainer: "#e4ddf6",
    },
  },
  pink: {
    light: {
      primary: "#9f3567",
      onPrimary: "#ffffff",
      container: "#f5dae7",
      onContainer: "#3a1024",
    },
    dark: {
      primary: "#e3a0bf",
      onPrimary: "#47132b",
      container: "#6c2446",
      onContainer: "#f5dae7",
    },
  },
  coral: {
    light: {
      primary: "#a3422d",
      onPrimary: "#ffffff",
      container: "#f5ddd4",
      onContainer: "#3a140b",
    },
    dark: {
      primary: "#ec9c86",
      onPrimary: "#4a190c",
      container: "#6e2d1c",
      onContainer: "#f5ddd4",
    },
  },
  mint: {
    light: {
      primary: "#1f6f5a",
      onPrimary: "#ffffff",
      container: "#d5ede5",
      onContainer: "#0a2d24",
    },
    dark: {
      primary: "#86d3bf",
      onPrimary: "#0b3328",
      container: "#1a4f40",
      onContainer: "#d5ede5",
    },
  },
  magenta: {
    light: {
      primary: "#8e2f77",
      onPrimary: "#ffffff",
      container: "#f3d9ec",
      onContainer: "#3b1030",
    },
    dark: {
      primary: "#de9bcc",
      onPrimary: "#4a173c",
      container: "#6d265b",
      onContainer: "#f3d9ec",
    },
  },
  brown: {
    light: {
      primary: "#76502c",
      onPrimary: "#ffffff",
      container: "#efe1d2",
      onContainer: "#2c1a09",
    },
    dark: {
      primary: "#d1ad86",
      onPrimary: "#3b2410",
      container: "#553a20",
      onContainer: "#efe1d2",
    },
  },
  gold: {
    light: {
      primary: "#7d5c0a",
      onPrimary: "#ffffff",
      container: "#f3e7c9",
      onContainer: "#302205",
    },
    dark: {
      primary: "#d8b95f",
      onPrimary: "#382c07",
      container: "#574310",
      onContainer: "#f3e7c9",
    },
  },
  olive: {
    light: {
      primary: "#5f6520",
      onPrimary: "#ffffff",
      container: "#e6ebc6",
      onContainer: "#23260a",
    },
    dark: {
      primary: "#bcc47a",
      onPrimary: "#2f330d",
      container: "#454b15",
      onContainer: "#e6ebc6",
    },
  },
  teal: {
    light: {
      primary: "#1a6a6a",
      onPrimary: "#ffffff",
      container: "#d0eceb",
      onContainer: "#062b2b",
    },
    dark: {
      primary: "#7fcfcd",
      onPrimary: "#093434",
      container: "#155050",
      onContainer: "#d0eceb",
    },
  },
  navy: {
    light: {
      primary: "#2b3f6b",
      onPrimary: "#ffffff",
      container: "#dce3f2",
      onContainer: "#101b33",
    },
    dark: {
      primary: "#9fb2dd",
      onPrimary: "#1a2746",
      container: "#2c3d63",
      onContainer: "#dce3f2",
    },
  },
  plum: {
    light: {
      primary: "#6d3564",
      onPrimary: "#ffffff",
      container: "#efdced",
      onContainer: "#2d1129",
    },
    dark: {
      primary: "#cba1c5",
      onPrimary: "#3a1b35",
      container: "#55304f",
      onContainer: "#efdced",
    },
  },
  rose: {
    light: {
      primary: "#9b3350",
      onPrimary: "#ffffff",
      container: "#f5dbe3",
      onContainer: "#3a0f1c",
    },
    dark: {
      primary: "#e89eb3",
      onPrimary: "#4a1627",
      container: "#6c2a3c",
      onContainer: "#f5dbe3",
    },
  },
  slate: {
    light: {
      primary: "#3e4752",
      onPrimary: "#ffffff",
      container: "#e1e5ea",
      onContainer: "#1a1f24",
    },
    dark: {
      primary: "#c4cbd4",
      onPrimary: "#1f242a",
      container: "#384049",
      onContainer: "#e1e5ea",
    },
  },
};

export const MIN_FONT_SCALE = 0.85;
export const MAX_FONT_SCALE = 1.3;

export const theme = $state<{
  mode: ThemeMode;
  preference: ThemePreference;
  lightAccent: AccentId;
  darkAccent: AccentId;
  customLight: string | null;
  customDark: string | null;
  fontScale: number;
}>({
  mode: "light",
  preference: "system",
  lightAccent: "urara",
  darkAccent: "urara",
  customLight: null,
  customDark: null,
  fontScale: 1,
});

const THEME_KEY = "urara-desktop.theme";
const LIGHT_ACCENT_KEY = "urara-desktop.accent.light";
const DARK_ACCENT_KEY = "urara-desktop.accent.dark";
const CUSTOM_LIGHT_KEY = "urara-desktop.accent.custom.light";
const CUSTOM_DARK_KEY = "urara-desktop.accent.custom.dark";
const FONT_SCALE_KEY = "urara-desktop.fontScale";

function isHexColor(value: string): boolean {
  return /^#[0-9a-fA-F]{6}$/.test(value.trim());
}

function hexToRgb(hex: string): [number, number, number] {
  const value = hex.replace("#", "");
  return [
    Number.parseInt(value.slice(0, 2), 16),
    Number.parseInt(value.slice(2, 4), 16),
    Number.parseInt(value.slice(4, 6), 16),
  ];
}

function rgbToHex(red: number, green: number, blue: number): string {
  const clamp = (value: number) =>
    Math.max(0, Math.min(255, Math.round(value)));
  return `#${[red, green, blue]
    .map((value) => clamp(value).toString(16).padStart(2, "0"))
    .join("")}`;
}

function mixHex(hex: string, target: string, ratio: number): string {
  const [r1, g1, b1] = hexToRgb(hex);
  const [r2, g2, b2] = hexToRgb(target);
  return rgbToHex(
    r1 + (r2 - r1) * ratio,
    g1 + (g2 - g1) * ratio,
    b1 + (b2 - b1) * ratio,
  );
}

function relativeLuminance(hex: string): number {
  const [r, g, b] = hexToRgb(hex).map((value) => {
    const channel = value / 255;
    return channel <= 0.03928
      ? channel / 12.92
      : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * (r ?? 0) + 0.7152 * (g ?? 0) + 0.0722 * (b ?? 0);
}

export function customAccentPalette(
  hex: string,
  target: AccentTarget,
): AccentColors {
  const primary = hex.trim().toLowerCase();
  const onPrimary =
    relativeLuminance(primary) > 0.55 ? "#121417" : "#ffffff";
  const container =
    target === "light"
      ? mixHex(primary, "#ffffff", 0.85)
      : mixHex(primary, "#000000", 0.68);
  const onContainer =
    target === "light"
      ? mixHex(primary, "#000000", 0.35)
      : mixHex(primary, "#ffffff", 0.45);
  return { primary, onPrimary, container, onContainer };
}

let mediaQuery: MediaQueryList | null = null;

function isThemePreference(value: string): value is ThemePreference {
  return value === "system" || value === "light" || value === "dark";
}

function isAccentId(value: string): value is AccentId {
  return Object.prototype.hasOwnProperty.call(ACCENT_PALETTES, value);
}

export function clampFontScale(value: number): number {
  if (!Number.isFinite(value)) return 1;
  return Math.min(MAX_FONT_SCALE, Math.max(MIN_FONT_SCALE, Math.round(value * 100) / 100));
}

export function accentPalette(id: AccentId, target: AccentTarget): AccentColors {
  return ACCENT_PALETTES[id][target];
}

function systemPrefersDark(): boolean {
  return (
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-color-scheme: dark)").matches
  );
}

function applyTheme(): void {
  const dark =
    theme.preference === "system"
      ? systemPrefersDark()
      : theme.preference === "dark";
  const resolved: ThemeMode = dark ? "dark" : "light";
  theme.mode = resolved;
  if (typeof document === "undefined") return;

  const root = document.documentElement;
  root.dataset.theme = resolved;
  const custom = resolved === "dark" ? theme.customDark : theme.customLight;
  const colors = custom && isHexColor(custom)
    ? customAccentPalette(custom, resolved)
    : accentPalette(
        resolved === "dark" ? theme.darkAccent : theme.lightAccent,
        resolved,
      );
  const vars: Record<string, string> = {
    "--u-brand": colors.primary,
    "--u-brand-ink": colors.onPrimary,
    "--u-brand-soft": colors.container,
    "--primary": colors.primary,
    "--primary-foreground": colors.onPrimary,
    "--ring": colors.primary,
    "--sidebar-primary": colors.primary,
    "--sidebar-primary-foreground": colors.onPrimary,
    "--sidebar-accent": colors.container,
    "--sidebar-accent-foreground": colors.onContainer,
    "--sidebar-ring": colors.primary,
    "--chart-1": colors.primary,
    "--u-font-scale": String(theme.fontScale),
  };
  for (const [name, value] of Object.entries(vars)) {
    root.style.setProperty(name, value);
  }
}

function persist(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    // storage may be unavailable in private contexts
  }
}



export function initTheme(): void {
  try {
    const savedTheme = localStorage.getItem(THEME_KEY);
    if (savedTheme && isThemePreference(savedTheme)) {
      theme.preference = savedTheme;
    }
    const savedLight = localStorage.getItem(LIGHT_ACCENT_KEY);
    if (savedLight && isAccentId(savedLight)) theme.lightAccent = savedLight;
    const savedDark = localStorage.getItem(DARK_ACCENT_KEY);
    if (savedDark && isAccentId(savedDark)) theme.darkAccent = savedDark;
    const savedCustomLight = localStorage.getItem(CUSTOM_LIGHT_KEY);
    if (savedCustomLight && isHexColor(savedCustomLight)) {
      theme.customLight = savedCustomLight;
    }
    const savedCustomDark = localStorage.getItem(CUSTOM_DARK_KEY);
    if (savedCustomDark && isHexColor(savedCustomDark)) {
      theme.customDark = savedCustomDark;
    }
    const savedScale = localStorage.getItem(FONT_SCALE_KEY);
    if (savedScale !== null) {
      theme.fontScale = clampFontScale(Number(savedScale));
    }
  } catch {
    // ignore unavailable storage
  }
  if (
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    !mediaQuery
  ) {
    mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
    mediaQuery.addEventListener("change", () => {
      if (theme.preference === "system") applyTheme();
    });
  }
  applyTheme();
}

export function setThemePreference(preference: ThemePreference): void {
  theme.preference = preference;
  persist(THEME_KEY, preference);
  applyTheme();
}

export function setAccentColor(target: AccentTarget, id: AccentId): void {
  if (target === "light") {
    theme.lightAccent = id;
    theme.customLight = null;
    try {
      localStorage.removeItem(CUSTOM_LIGHT_KEY);
    } catch {
      // storage may be unavailable
    }
  } else {
    theme.darkAccent = id;
    theme.customDark = null;
    try {
      localStorage.removeItem(CUSTOM_DARK_KEY);
    } catch {
      // storage may be unavailable
    }
  }
  persist(target === "light" ? LIGHT_ACCENT_KEY : DARK_ACCENT_KEY, id);
  applyTheme();
}

export function setCustomAccent(
  target: AccentTarget,
  hex: string,
): void {
  const value = hex.trim().toLowerCase();
  if (!isHexColor(value)) return;
  if (target === "light") theme.customLight = value;
  else theme.customDark = value;
  persist(target === "light" ? CUSTOM_LIGHT_KEY : CUSTOM_DARK_KEY, value);
  applyTheme();
}

export function resetCustomAccent(target: AccentTarget): void {
  if (target === "light") theme.customLight = null;
  else theme.customDark = null;
  try {
    localStorage.removeItem(
      target === "light" ? CUSTOM_LIGHT_KEY : CUSTOM_DARK_KEY,
    );
  } catch {
    // storage may be unavailable
  }
  applyTheme();
}

export function setFontScale(scale: number): void {
  theme.fontScale = clampFontScale(scale);
  persist(FONT_SCALE_KEY, String(theme.fontScale));
  applyTheme();
}
