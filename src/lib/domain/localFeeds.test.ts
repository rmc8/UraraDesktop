import { describe, expect, it } from "vitest";
import { parseLocalFeeds, serializeLocalFeeds } from "$lib/domain/localFeeds";

describe("local feeds", () => {
  it("parses valid definitions and skips malformed items", () => {
    const parsed = parseLocalFeeds(
      JSON.stringify([
        { id: "a", name: " Media ", filters: ["media", "media", "nope"] },
        { id: "b", name: "   ", filters: [] },
        { id: "", name: "Bad", filters: [] },
        { id: "c", name: "Japanese", filters: ["japanese", "hideReplies"] },
      ]),
    );
    expect(parsed).toEqual([
      { id: "a", name: "Media", filters: ["media"] },
      { id: "c", name: "Japanese", filters: ["japanese", "hideReplies"] },
    ]);
  });

  it("round-trips through serialization and tolerates bad input", () => {
    const feeds = [{ id: "a", name: "Media", filters: ["media"] as const }];
    expect(parseLocalFeeds(serializeLocalFeeds(feeds as never))).toEqual([
      { id: "a", name: "Media", filters: ["media"] },
    ]);
    expect(parseLocalFeeds("not json")).toEqual([]);
    expect(parseLocalFeeds("{}")).toEqual([]);
  });
});
