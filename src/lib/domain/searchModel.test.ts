import { describe, expect, it } from "vitest";
import {
  emptySearchFilters,
  searchFiltersPayload,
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
        author: " @alice.test ",
        mentions: "@bob.test",
        sort: "latest",
      }),
    ).toEqual({
      since: "2026-01-01",
      until: "2026-02-01",
      lang: "ja",
      author: "alice.test",
      mentions: "bob.test",
      sort: "latest",
    });
  });
});
