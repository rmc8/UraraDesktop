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

export function addLocalMutedRegex(raw: string): boolean {
  const pattern = raw.trim();
  if (!pattern || pattern.length > 200) return false;
  try {
    new RegExp(pattern, "iu");
  } catch {
    return false;
  }
  if (localPrefs.localMutedRegexes.includes(pattern)) return false;
  if (localPrefs.localMutedRegexes.length >= 50) return false;
  localPrefs.localMutedRegexes = [...localPrefs.localMutedRegexes, pattern];
  persistPrefs();
  return true;
}

export function removeLocalMutedRegex(pattern: string): void {
  localPrefs.localMutedRegexes = localPrefs.localMutedRegexes.filter(
    (item) => item !== pattern,
  );
  persistPrefs();
}

export function addRepostMutedActor(raw: string): boolean {
  const actor = raw.trim().replace(/^@/, "").toLocaleLowerCase();
  if (!actor || actor.length > 100) return false;
  if (localPrefs.repostMutedActors.includes(actor)) return false;
  if (localPrefs.repostMutedActors.length >= 100) return false;
  localPrefs.repostMutedActors = [...localPrefs.repostMutedActors, actor];
  persistPrefs();
  return true;
}

export function removeRepostMutedActor(actor: string): void {
  localPrefs.repostMutedActors = localPrefs.repostMutedActors.filter(
    (item) => item !== actor,
  );
  persistPrefs();
}

export function toggleContentLanguage(language: string): void {
  const selected = localPrefs.contentLanguages.includes(language);
  localPrefs.contentLanguages = selected
    ? localPrefs.contentLanguages.filter((item) => item !== language)
    : [...localPrefs.contentLanguages, language].slice(0, 20);
  persistPrefs();
}
