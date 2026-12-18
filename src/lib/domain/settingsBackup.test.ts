import { beforeEach, describe, expect, it } from "vitest";
import {
  applySettingsBackup,
  parseSettingsBackup,
  serializeSettingsBackup,
} from "$lib/domain/settingsBackup";

describe("settingsBackup", () => {
  beforeEach(() => {
    localStorage.clear();
  });

  it("collects only urara-desktop keys and restores them", () => {
    localStorage.setItem("urara-desktop.locale", "ja");
    localStorage.setItem("urara-desktop.theme", "dark");
    localStorage.setItem("other.key", "skip");
    const raw = serializeSettingsBackup(localStorage);
    const backup = parseSettingsBackup(raw);
    expect(backup).not.toBeNull();
    expect(Object.keys(backup?.values ?? {}).sort()).toEqual([
      "urara-desktop.locale",
      "urara-desktop.theme",
    ]);

    localStorage.clear();
    expect(applySettingsBackup(backup!, localStorage)).toBe(2);
    expect(localStorage.getItem("urara-desktop.locale")).toBe("ja");
    expect(localStorage.getItem("urara-desktop.theme")).toBe("dark");
  });

  it("rejects malformed or unsupported backups", () => {
    expect(parseSettingsBackup("not json")).toBeNull();
    expect(parseSettingsBackup(JSON.stringify({ version: 2, values: {} }))).toBeNull();
    expect(
      parseSettingsBackup(JSON.stringify({ version: 1, values: [] })),
    ).toBeNull();
    const filtered = parseSettingsBackup(
      JSON.stringify({
        version: 1,
        values: {
          "urara-desktop.ok": "1",
          "outside.key": "nope",
          "urara-desktop.bad": 5,
        },
      }),
    );
    expect(filtered?.values).toEqual({ "urara-desktop.ok": "1" });
  });
});
