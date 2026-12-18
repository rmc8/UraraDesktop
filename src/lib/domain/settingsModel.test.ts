import { describe, expect, it } from "vitest";
import { labelVisibility } from "$lib/domain/settingsModel";

describe("labelVisibility", () => {
  it("defaults to show when unset", () => {
    expect(labelVisibility(null, "nudity")).toBe("show");
    expect(
      labelVisibility(
        { adultContentEnabled: false, labels: [] },
        "nudity",
      ),
    ).toBe("show");
  });

  it("returns the stored visibility", () => {
    expect(
      labelVisibility(
        {
          adultContentEnabled: true,
          labels: [{ label: "nudity", visibility: "warn" }],
        },
        "nudity",
      ),
    ).toBe("warn");
  });
});
