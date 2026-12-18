import { describe, expect, it } from "vitest";
import {
  emptySearchFilters,
  searchFiltersPayload,
  searchQueryText,
} from "$lib/domain/searchModel";

describe("search filters", () => {
  it("returns undefined when every filter is empty", () => {
    expect(searchFiltersPayload(emptySearchFilters())).toBeUndefined();
    expect(
      searchFiltersPayload({ ...emptySearchFilters(), author: "  @ " }),
    ).toBeUndefined();
  });

  it("trims values and strips leading @ from handles", () => {
    expect(
      searchFiltersPayload({
        since: "2026-01-01",
        until: "2026-02-01",
        lang: " ja ",
        domain: " example.com ",
        author: " @alice.test ",
        mentions: "@bob.test",
        sort: "latest",
        exactPhrase: false,
      }),
    ).toEqual({
      since: "2026-01-01",
      until: "2026-02-01",
      lang: "ja",
      domain: "example.com",
      author: "alice.test",
      mentions: "bob.test",
      sort: "latest",
    });
  });

  it("quotes the query only when exact phrase is enabled", () => {
    const filters = emptySearchFilters();
    expect(searchQueryText("  hello world ", filters)).toBe("hello world");
    expect(
      searchQueryText(" hello world ", { ...filters, exactPhrase: true }),
    ).toBe('"hello world"');
    expect(
      searchQueryText('"already"', { ...filters, exactPhrase: true }),
    ).toBe('"already"');
    expect(
      searchQueryText('a "quote" here', { ...filters, exactPhrase: true }),
    ).toBe('"a quote here"');
  });
});
