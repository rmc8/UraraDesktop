import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import type { StandardSiteInfo } from "$lib/domain/post";
import {
  clearStandardSiteActions,
  standardSiteActionFor,
  toggleStandardSite,
} from "$lib/state/standardSiteActions.svelte";

const document: StandardSiteInfo = {
  kind: "document",
  subjectUri: "at://did:plc:alice/site.standard.document/entry1",
  count: 2,
};

describe("standard.site actions", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearStandardSiteActions();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    clearStandardSiteActions();
  });

  it("recommends and un-recommends documents", async () => {
    invokeMock.mockResolvedValueOnce(
      "at://did:plc:me/site.standard.graph.recommend/r1",
    );
    await toggleStandardSite(document);
    expect(invokeMock).toHaveBeenLastCalledWith(
      "toggle_standard_site_reaction",
      {
        subjectUri: document.subjectUri,
        publication: false,
        currentUri: null,
      },
    );
    expect(standardSiteActionFor(document).reacted).toBe(true);
    expect(standardSiteActionFor(document).count).toBe(3);

    invokeMock.mockResolvedValueOnce(null);
    await toggleStandardSite(document);
    expect(invokeMock).toHaveBeenLastCalledWith(
      "toggle_standard_site_reaction",
      {
        subjectUri: document.subjectUri,
        publication: false,
        currentUri: "at://did:plc:me/site.standard.graph.recommend/r1",
      },
    );
    expect(standardSiteActionFor(document).reacted).toBe(false);
    expect(standardSiteActionFor(document).count).toBe(2);
  });

  it("subscribes and unsubscribes publications", async () => {
    const publication: StandardSiteInfo = {
      kind: "publication",
      subjectUri: "at://did:plc:abc/site.standard.publication/main",
      count: 10,
    };
    invokeMock.mockResolvedValueOnce(
      "at://did:plc:me/site.standard.graph.subscription/s1",
    );
    await toggleStandardSite(publication);
    expect(invokeMock).toHaveBeenLastCalledWith(
      "toggle_standard_site_reaction",
      {
        subjectUri: publication.subjectUri,
        publication: true,
        currentUri: null,
      },
    );
    expect(standardSiteActionFor(publication).reacted).toBe(true);
    expect(standardSiteActionFor(publication).count).toBe(11);
  });

  it("rolls back and records an error when a toggle fails", async () => {
    invokeMock.mockRejectedValueOnce({
      code: "standardSite",
      detail: "offline",
    });
    await toggleStandardSite(document);
    expect(standardSiteActionFor(document).reacted).toBe(false);
    expect(standardSiteActionFor(document).count).toBe(2);
    expect(standardSiteActionFor(document).error?.detail).toBe("offline");
  });

  it("toggles locally in the browser preview", async () => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    await toggleStandardSite(document);
    expect(invokeMock).not.toHaveBeenCalled();
    expect(standardSiteActionFor(document).reacted).toBe(true);
    expect(standardSiteActionFor(document).count).toBe(3);
  });
});
