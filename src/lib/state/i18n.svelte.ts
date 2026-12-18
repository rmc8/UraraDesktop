import { de } from "../i18n/de";
import { en } from "../i18n/en";
import { es } from "../i18n/es";
import { fr } from "../i18n/fr";
import { ja } from "../i18n/ja";
import { ko } from "../i18n/ko";
import { pt } from "../i18n/pt";

export const SUPPORTED_LOCALES = [
  "en",
  "ja",
  "de",
  "es",
  "fr",
  "ko",
  "pt",
] as const;

export type Locale = (typeof SUPPORTED_LOCALES)[number];

export const localeNames: Record<Locale, string> = {
  en: "English",
  ja: "日本語",
  de: "Deutsch",
  es: "Español",
  fr: "Français",
  ko: "한국어",
  pt: "Português",
};

const messages: Record<Locale, Record<string, string>> = {
  en,
  ja,
  de,
  es,
  fr,
  ko,
  pt,
};

const STORAGE_KEY = "urara-desktop.locale";

export const i18n = $state<{ locale: Locale }>({ locale: "en" });

function isLocale(value: string): value is Locale {
  return (SUPPORTED_LOCALES as readonly string[]).includes(value);
}

function applyLocale(locale: Locale) {
  i18n.locale = locale;
  if (typeof document !== "undefined") {
    document.documentElement.lang = locale;
  }
  try {
    localStorage.setItem(STORAGE_KEY, locale);
  } catch {
    // storage may be unavailable in private contexts
  }
}

function detectLocale(): Locale {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved && isLocale(saved)) return saved;
  } catch {
    // ignore storage failures
  }
  if (typeof navigator !== "undefined") {
    const languages = navigator.languages?.length
      ? navigator.languages
      : [navigator.language];
    for (const tag of languages) {
      const base = tag.toLowerCase().split("-")[0];
      if (isLocale(base)) return base;
    }
  }
  return "en";
}

export function initI18n() {
  applyLocale(detectLocale());
}

export function setLocale(locale: Locale) {
  applyLocale(locale);
}

export function t(
  key: string,
  params: Record<string, string | number> = {},
): string {
  const table = messages[i18n.locale] ?? messages.en;
  const template = table[key] ?? messages.en[key] ?? key;
  return template.replace(/\{(\w+)\}/g, (_, name: string) =>
    name in params ? String(params[name]) : `{${name}}`,
  );
}
