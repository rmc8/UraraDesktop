import { describe, expect, it } from "vitest";
import {
  formatScheduleInput,
  isScheduledDue,
  parseScheduleInput,
  parseScheduledPosts,
  scheduledDraftHasContent,
} from "$lib/domain/scheduleModel";

describe("scheduleModel", () => {
  it("parses stored scheduled posts and skips malformed entries", () => {
    const items = parseScheduledPosts(
      JSON.stringify([
        {
          id: "s1",
          dueAt: 1_800_000_000_000,
          draft: { text: "Later", selfLabels: ["sexual"] },
        },
        { id: "s2", dueAt: "soon", draft: { text: "Bad" } },
        { id: "", dueAt: 1, draft: { text: "No id" } },
        null,
      ]),
    );
    expect(items).toHaveLength(1);
    expect(items[0]?.id).toBe("s1");
    expect(items[0]?.draft.text).toBe("Later");
    expect(items[0]?.draft.selfLabels).toEqual(["sexual"]);
    expect(parseScheduledPosts("not json")).toEqual([]);
  });

  it("formats and parses the datetime-local input", () => {
    const date = new Date(2026, 0, 2, 3, 4);
    const value = formatScheduleInput(date);
    expect(value).toBe("2026-01-02T03:04");
    expect(parseScheduleInput(value)).toBe(date.getTime());
    expect(parseScheduleInput("")).toBeNull();
    expect(parseScheduleInput("nope")).toBeNull();
  });

  it("requires content and only runs due, non-failed entries", () => {
    expect(scheduledDraftHasContent({ text: "  " })).toBe(false);
    expect(scheduledDraftHasContent({ text: "Hi" })).toBe(true);
    expect(
      scheduledDraftHasContent({
        text: "",
        images: [
          { dataUrl: "data:image/png;base64,aA==", mimeType: "image/png", alt: "" },
        ],
      }),
    ).toBe(true);
    const draft = { text: "Hi" };
    expect(isScheduledDue({ id: "a", dueAt: 100, draft }, 101)).toBe(true);
    expect(isScheduledDue({ id: "a", dueAt: 200, draft }, 101)).toBe(false);
    expect(
      isScheduledDue({ id: "a", dueAt: 100, draft, error: "boom" }, 101),
    ).toBe(false);
  });
});
