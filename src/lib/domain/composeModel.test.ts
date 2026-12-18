import { describe, expect, it } from "vitest";
import { parseStoredDraft, pollEndsAt } from "$lib/domain/composeModel";

describe("composeModel", () => {
  it("computes poll end times from the chosen duration", () => {
    const now = Date.parse("2026-01-01T00:00:00.000Z");
    expect(pollEndsAt("1h", now)).toBe("2026-01-01T01:00:00.000Z");
    expect(pollEndsAt("12h", now)).toBe("2026-01-01T12:00:00.000Z");
    expect(pollEndsAt("7d", now)).toBe("2026-01-08T00:00:00.000Z");
  });

  it("parses JSON drafts with images, thread state, and polls", () => {
    const draft = parseStoredDraft(
      JSON.stringify({
        text: "Hello",
        images: [
          {
            dataUrl: "data:image/png;base64,aGVsbG8=",
            mimeType: "image/png",
            alt: "Greeting",
            width: 10,
            height: 20,
          },
          { dataUrl: 5 },
        ],
        threadRoot: { uri: "at://a", cid: "c1" },
        threadParent: { uri: "at://b", cid: "c2" },
        threadActive: true,
        poll: { options: ["Yes", "No"], duration: "1d" },
        selfLabels: ["sexual", "unknown", 5],
      }),
    );

    expect(draft.text).toBe("Hello");
    expect(draft.images).toEqual([
      {
        dataUrl: "data:image/png;base64,aGVsbG8=",
        mimeType: "image/png",
        alt: "Greeting",
        width: 10,
        height: 20,
      },
    ]);
    expect(draft.threadRoot).toEqual({ uri: "at://a", cid: "c1" });
    expect(draft.threadParent).toEqual({ uri: "at://b", cid: "c2" });
    expect(draft.threadActive).toBe(true);
    expect(draft.poll).toEqual({ options: ["Yes", "No"], duration: "1d" });
    expect(draft.selfLabels).toEqual(["sexual"]);
  });

  it("keeps legacy plain-text drafts readable", () => {
    expect(parseStoredDraft("old draft")).toEqual({ text: "old draft" });
    expect(parseStoredDraft(null)).toEqual({ text: "" });
  });
});
