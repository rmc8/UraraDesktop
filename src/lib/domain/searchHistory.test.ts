import { describe, expect, it } from "vitest";
import {
  addRecentQuery,
  addSavedQuery,
  normalizeSearchQuery,
  parseStoredQueries,
  SEARCH_HISTORY_LIMIT,
} from "$lib/domain/searchHistory";

describe("search history helpers", () => {
  it("normalizes whitespace", () => {
    expect(normalizeSearchQuery("  hello   world  ")).toBe("hello world");
  });

  it("moves repeated queries to the front and caps the list", () => {
    let history: string[] = [];
    for (let i = 0; i < SEARCH_HISTORY_LIMIT + 2; i += 1) {
      history = addRecentQuery(history, `query ${i}`);
    }
    expect(history).toHaveLength(SEARCH_HISTORY_LIMIT);
    expect(history[0]).toBe(`query ${SEARCH_HISTORY_LIMIT + 1}`);

    history = addRecentQuery(history, "QUERY 0");
    expect(history).toHaveLength(SEARCH_HISTORY_LIMIT);
    expect(history[0]).toBe("QUERY 0");
    expect(history.filter((item) => item.toLowerCase() === "query 0")).toEqual(
      ["QUERY 0"],
    );
  });

  it("ignores blank queries", () => {
    expect(addRecentQuery(["alpha"], "   ")).toEqual(["alpha"]);
    expect(addSavedQuery(["alpha"], "   ")).toEqual(["alpha"]);
  });

  it("keeps saved queries unique case-insensitively", () => {
    const saved = addSavedQuery(addSavedQuery([], "alpha"), "ALPHA");
    expect(saved).toEqual(["alpha"]);
  });

  it("parses stored lists defensively", () => {
    expect(parseStoredQueries(null)).toEqual([]);
    expect(parseStoredQueries("not json")).toEqual([]);
    expect(parseStoredQueries('{"a":1}')).toEqual([]);
    expect(
      parseStoredQueries('[" alpha ", 3, "", "Alpha", "beta", null]', 2),
    ).toEqual(["alpha", "beta"]);
  });
});
