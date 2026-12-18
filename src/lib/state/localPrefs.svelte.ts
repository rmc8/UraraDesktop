import {
  DEFAULT_LOCAL_PREFS,
  parseLocalPrefs,
  type LocalPrefs,
} from "$lib/domain/localPrefs";

const STORAGE_KEY = "urara-desktop.local-prefs";

function readPrefs(): LocalPrefs {
  try {
    return parseLocalPrefs(localStorage.getItem(STORAGE_KEY));
  } catch {
    return { ...DEFAULT_LOCAL_PREFS, localMutedKeywords: [] };
  }
}

function persistPrefs(): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(localPrefs));
  } catch {
    // storage may be unavailable in private contexts
  }
}

function applyReduceMotion(reduce: boolean): void {
  if (typeof document === "undefined") return;
  document.documentElement.classList.toggle("reduce-motion", reduce);
}

export const localPrefs = $state<LocalPrefs>(readPrefs());
applyReduceMotion(localPrefs.reduceMotion);

export function setLocalPref<K extends keyof LocalPrefs>(
  key: K,
  value: LocalPrefs[K],
): void {
  localPrefs[key] = value;
  if (key === "reduceMotion") applyReduceMotion(Boolean(value));
  persistPrefs();
}

export function addLocalMutedKeyword(raw: string): boolean {
  const keyword = raw.trim();
  if (!keyword) return false;
  if (
    localPrefs.localMutedKeywords.some(
      (item) => item.toLocaleLowerCase() === keyword.toLocaleLowerCase(),
    )
  ) {
    return false;
  }
  localPrefs.localMutedKeywords = [
    ...localPrefs.localMutedKeywords,
    keyword,
  ];
  persistPrefs();
  return true;
}

export function removeLocalMutedKeyword(keyword: string): void {
  localPrefs.localMutedKeywords = localPrefs.localMutedKeywords.filter(
    (item) => item !== keyword,
  );
  persistPrefs();
}
