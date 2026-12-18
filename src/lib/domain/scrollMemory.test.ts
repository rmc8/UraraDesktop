import { describe, expect, it } from "vitest";
import { accountScrollKey, parseScrollPositions } from "$lib/domain/scrollMemory";

describe("parseScrollPositions", () => {
  it("keeps positive finite offsets and rounds them", () => {
    expect(
      parseScrollPositions(
        JSON.stringify({
          "did:plc:a:column:1": 123.6,
          "did:plc:a:column:2": 0,
          negative: -4,
          text: "100",
          infinite: null,
        }),
      ),
    ).toEqual({ "did:plc:a:column:1": 124 });
  });

  it("returns an empty map for malformed storage", () => {
    expect(parseScrollPositions(null)).toEqual({});
    expect(parseScrollPositions("not json")).toEqual({});
    expect(parseScrollPositions("[]")).toEqual({});
    expect(parseScrollPositions('"value"')).toEqual({});
  });
});

describe("accountScrollKey", () => {
  it("namespaces keys by account and falls back to local", () => {
    expect(accountScrollKey("did:plc:alice", "column:1")).toBe(
      "did:plc:alice:column:1",
    );
    expect(accountScrollKey(null, "feed:following")).toBe(
      "local:feed:following",
    );
  });
});
