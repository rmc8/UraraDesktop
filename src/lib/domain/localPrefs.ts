export interface LocalPrefs {
  /** Block publishing when an attached image has no ALT text. */
  requireAltText: boolean;
  /** Start video embeds automatically when they scroll into view. */
  autoplayVideos: boolean;
  /** Disable transitions and animations across the interface. */
  reduceMotion: boolean;
  /** Hide like/repost/reply counts in post cards. */
  hideReactionCounts: boolean;
  /** Hide the sidebar and right rail for a distraction-free timeline. */
  zenMode: boolean;
  /** Show the timeline quick filter bar. */
  showQuickFilterBar: boolean;
  /** Translate timeline posts whose language differs from the target. */
  autoTranslate: boolean;
  /** Target language tag for post translation. */
  translationLanguage: string;
  /** Default language tag applied to new posts when empty. */
  defaultPostLanguage: string;
  /** Device-local keyword mute rules applied on top of server muted words. */
  localMutedKeywords: string[];
}

export const DEFAULT_LOCAL_PREFS: LocalPrefs = {
  requireAltText: false,
  autoplayVideos: false,
  reduceMotion: false,
  hideReactionCounts: false,
  zenMode: false,
  showQuickFilterBar: false,
  autoTranslate: false,
  translationLanguage: "en",
  defaultPostLanguage: "",
  localMutedKeywords: [],
};

const MAX_LOCAL_KEYWORDS = 100;
const MAX_KEYWORD_CHARS = 100;

function cleanKeywords(value: unknown): string[] {
  if (!Array.isArray(value)) return [];
  const cleaned: string[] = [];
  for (const item of value) {
    if (typeof item !== "string") continue;
    const keyword = item.trim().slice(0, MAX_KEYWORD_CHARS);
    if (!keyword) continue;
    if (cleaned.some((existing) => existing === keyword)) continue;
    cleaned.push(keyword);
    if (cleaned.length >= MAX_LOCAL_KEYWORDS) break;
  }
  return cleaned;
}

/** Parse persisted local preferences, falling back to defaults per field. */
export function parseLocalPrefs(raw: string | null): LocalPrefs {
  if (!raw) return { ...DEFAULT_LOCAL_PREFS, localMutedKeywords: [] };
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object") {
      return { ...DEFAULT_LOCAL_PREFS, localMutedKeywords: [] };
    }
    const data = parsed as Record<string, unknown>;
    const language =
      typeof data.translationLanguage === "string" &&
      /^[a-z]{2,3}(-[A-Za-z0-9]{2,8})?$/.test(data.translationLanguage.trim())
        ? data.translationLanguage.trim()
        : DEFAULT_LOCAL_PREFS.translationLanguage;
    const rawPostLanguage =
      typeof data.defaultPostLanguage === "string"
        ? data.defaultPostLanguage.trim()
        : "";
    const defaultPostLanguage =
      rawPostLanguage === "" ||
      /^[a-z]{2,3}(-[A-Za-z0-9]{2,8})?$/.test(rawPostLanguage)
        ? rawPostLanguage
        : DEFAULT_LOCAL_PREFS.defaultPostLanguage;
    return {
      requireAltText:
        typeof data.requireAltText === "boolean"
          ? data.requireAltText
          : DEFAULT_LOCAL_PREFS.requireAltText,
      autoplayVideos:
        typeof data.autoplayVideos === "boolean"
          ? data.autoplayVideos
          : DEFAULT_LOCAL_PREFS.autoplayVideos,
      reduceMotion:
        typeof data.reduceMotion === "boolean"
          ? data.reduceMotion
          : DEFAULT_LOCAL_PREFS.reduceMotion,
      hideReactionCounts:
        typeof data.hideReactionCounts === "boolean"
          ? data.hideReactionCounts
          : DEFAULT_LOCAL_PREFS.hideReactionCounts,
      zenMode:
        typeof data.zenMode === "boolean"
          ? data.zenMode
          : DEFAULT_LOCAL_PREFS.zenMode,
      showQuickFilterBar:
        typeof data.showQuickFilterBar === "boolean"
          ? data.showQuickFilterBar
          : DEFAULT_LOCAL_PREFS.showQuickFilterBar,
      autoTranslate:
        typeof data.autoTranslate === "boolean"
          ? data.autoTranslate
          : DEFAULT_LOCAL_PREFS.autoTranslate,
      translationLanguage: language,
      defaultPostLanguage,
      localMutedKeywords: cleanKeywords(data.localMutedKeywords),
    };
  } catch {
    return { ...DEFAULT_LOCAL_PREFS, localMutedKeywords: [] };
  }
}
