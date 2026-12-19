export interface LocalPrefs {
  /** Block publishing when an attached image has no ALT text. */
  requireAltText: boolean;
  /** Start video embeds automatically when they scroll into view. */
  autoplayVideos: boolean;
  /** Disable transitions and animations across the interface. */
  reduceMotion: boolean;
  /** Hide like/repost/reply counts in post cards. */
  hideReactionCounts: boolean;
  /** Hide horizontal scrollbars in profile tabs and image strips. */
  hideHorizontalScrollbars: boolean;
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
  /** Device-local regular expression mute rules. */
  localMutedRegexes: string[];
  /** Actor handles or DIDs whose reposts are hidden. */
  repostMutedActors: string[];
  /** Allowed post languages; empty means no language filtering. */
  contentLanguages: string[];
  /** Layout for multi-image posts: grid or horizontal square strip. */
  imageLayoutMode: "grid" | "horizontal";
  /** Open profiles and threads directly as deck columns instead of the window. */
  openInDeckDirectly: boolean;
}

export const DEFAULT_LOCAL_PREFS: LocalPrefs = {
  requireAltText: false,
  autoplayVideos: false,
  reduceMotion: false,
  hideReactionCounts: false,
  hideHorizontalScrollbars: false,
  zenMode: false,
  showQuickFilterBar: false,
  autoTranslate: false,
  translationLanguage: "en",
  defaultPostLanguage: "",
  localMutedKeywords: [],
  localMutedRegexes: [],
  repostMutedActors: [],
  contentLanguages: [],
  imageLayoutMode: "grid",
  openInDeckDirectly: false,
};

const MAX_LOCAL_KEYWORDS = 100;
const MAX_KEYWORD_CHARS = 100;
const MAX_LOCAL_REGEXES = 50;
const MAX_REGEX_CHARS = 200;
const MAX_REPOST_MUTED_ACTORS = 100;
const MAX_CONTENT_LANGUAGES = 20;

function cleanList(
  value: unknown,
  maxItems: number,
  maxChars: number,
): string[] {
  if (!Array.isArray(value)) return [];
  const cleaned: string[] = [];
  for (const item of value) {
    if (typeof item !== "string") continue;
    const keyword = item.trim().slice(0, maxChars);
    if (!keyword) continue;
    if (cleaned.some((existing) => existing === keyword)) continue;
    cleaned.push(keyword);
    if (cleaned.length >= maxItems) break;
  }
  return cleaned;
}

function cleanKeywords(value: unknown): string[] {
  return cleanList(value, MAX_LOCAL_KEYWORDS, MAX_KEYWORD_CHARS);
}

function cleanActors(value: unknown): string[] {
  return cleanList(value, MAX_REPOST_MUTED_ACTORS, MAX_KEYWORD_CHARS).map(
    (value) => value.replace(/^@/, "").toLocaleLowerCase(),
  );
}

function cleanContentLanguages(value: unknown): string[] {
  return cleanList(value, MAX_CONTENT_LANGUAGES, 35).filter((language) =>
    /^[a-z]{2,3}(-[A-Za-z0-9]{2,8})?$/.test(language),
  );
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
      hideHorizontalScrollbars:
        typeof data.hideHorizontalScrollbars === "boolean"
          ? data.hideHorizontalScrollbars
          : DEFAULT_LOCAL_PREFS.hideHorizontalScrollbars,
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
      localMutedRegexes: cleanList(
        data.localMutedRegexes,
        MAX_LOCAL_REGEXES,
        MAX_REGEX_CHARS,
      ),
      repostMutedActors: cleanActors(data.repostMutedActors),
      contentLanguages: cleanContentLanguages(data.contentLanguages),
      imageLayoutMode:
        data.imageLayoutMode === "horizontal" ? "horizontal" : "grid",
      openInDeckDirectly:
        typeof data.openInDeckDirectly === "boolean"
          ? data.openInDeckDirectly
          : DEFAULT_LOCAL_PREFS.openInDeckDirectly,
    };
  } catch {
    return { ...DEFAULT_LOCAL_PREFS, localMutedKeywords: [] };
  }
}
