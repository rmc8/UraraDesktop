import { beforeEach, describe, expect, it } from "vitest";
import { goBack, nav, navigate, selectView } from "$lib/navigation.svelte";

describe("navigation", () => {
  beforeEach(() => {
    selectView({ kind: "home" });
  });

  it("pushes a view and returns on goBack", () => {
    selectView({ kind: "home" });
    navigate({ kind: "profile", actor: "did:plc:alice" });
    navigate({ kind: "profile", actor: "did:plc:bob" });

    expect(nav.view).toEqual({ kind: "profile", actor: "did:plc:bob" });
    expect(nav.stack).toHaveLength(2);

    goBack();
    expect(nav.view).toEqual({ kind: "profile", actor: "did:plc:alice" });
    goBack();
    expect(nav.view).toEqual({ kind: "home" });
    goBack();
    expect(nav.view).toEqual({ kind: "home" });
  });

  it("ignores duplicate navigation to the current view", () => {
    navigate({ kind: "notifications" });
    navigate({ kind: "notifications" });

    expect(nav.stack).toEqual([{ kind: "home" }]);
  });

  it("clears history for top-level navigation", () => {
    navigate({ kind: "profile", actor: "did:plc:alice" });
    selectView({ kind: "search" });

    expect(nav.view).toEqual({ kind: "search" });
    expect(nav.stack).toEqual([]);
  });
});
