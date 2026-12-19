import { describe, expect, it } from "vitest";
import { DEFAULT_LOCAL_PREFS, parseLocalPrefs } from "$lib/domain/localPrefs";

describe("parseLocalPrefs", () => {
  it("returns defaults for missing or malformed storage", () => {
    expect(parseLocalPrefs(null)).toEqual(DEFAULT_LOCAL_PREFS);
    expect(parseLocalPrefs("{")).toEqual(DEFAULT_LOCAL_PREFS);
    expect(parseLocalPrefs("[]")).toEqual(DEFAULT_LOCAL_PREFS);
  });

  it("keeps valid booleans and falls back per field", () => {
    const parsed = parseLocalPrefs(
      JSON.stringify({
        requireAltText: true,
        autoplayVideos: "yes",
        hideReactionCounts: true,
        hideHorizontalScrollbars: true,
      }),
    );
    expect(parsed.requireAltText).toBe(true);
    expect(parsed.autoplayVideos).toBe(false);
    expect(parsed.hideReactionCounts).toBe(true);
    expect(parsed.hideHorizontalScrollbars).toBe(true);
  });

  it("cleans and deduplicates local keywords", () => {
    const parsed = parseLocalPrefs(
      JSON.stringify({
        localMutedKeywords: [" spoiler ", "spoiler", "", 5, "baseball"],
      }),
    );
    expect(parsed.localMutedKeywords).toEqual(["spoiler", "baseball"]);
  });

  it("validates the translation language tag", () => {
    expect(
      parseLocalPrefs(JSON.stringify({ translationLanguage: "ja" }))
        .translationLanguage,
    ).toBe("ja");
    expect(
      parseLocalPrefs(JSON.stringify({ translationLanguage: "zh-CN" }))
        .translationLanguage,
    ).toBe("zh-CN");
    expect(
      parseLocalPrefs(JSON.stringify({ translationLanguage: "bad tag!" }))
        .translationLanguage,
    ).toBe(DEFAULT_LOCAL_PREFS.translationLanguage);
  });

  it("parses the direct deck open preference", () => {
    expect(
      parseLocalPrefs(JSON.stringify({ openInDeckDirectly: true }))
        .openInDeckDirectly,
    ).toBe(true);
    expect(parseLocalPrefs(null).openInDeckDirectly).toBe(false);
  });

  it("parses the image layout mode", () => {
    expect(
      parseLocalPrefs(JSON.stringify({ imageLayoutMode: "horizontal" }))
        .imageLayoutMode,
    ).toBe("horizontal");
    expect(
      parseLocalPrefs(JSON.stringify({ imageLayoutMode: "unknown" }))
        .imageLayoutMode,
    ).toBe("grid");
    expect(parseLocalPrefs(null).imageLayoutMode).toBe("grid");
  });

  it("validates the default post language and allows auto", () => {
    expect(
      parseLocalPrefs(JSON.stringify({ defaultPostLanguage: " ja " }))
        .defaultPostLanguage,
    ).toBe("ja");
    expect(
      parseLocalPrefs(JSON.stringify({ defaultPostLanguage: "" }))
        .defaultPostLanguage,
    ).toBe("");
    expect(
      parseLocalPrefs(JSON.stringify({ defaultPostLanguage: "bad!" }))
        .defaultPostLanguage,
    ).toBe(DEFAULT_LOCAL_PREFS.defaultPostLanguage);
  });
});
