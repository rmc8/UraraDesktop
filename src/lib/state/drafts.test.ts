import { beforeEach, describe, expect, it } from "vitest";
import {
  clearDraftsState,
  draftsState,
  loadDrafts,
  newDraftId,
  removeDraft,
  setActiveDraft,
  upsertDraft,
} from "$lib/state/drafts.svelte";

const DID = "did:plc:alice";

describe("drafts state", () => {
  beforeEach(() => {
    localStorage.clear();
    clearDraftsState();
  });

  it("migrates the legacy single draft into the drafts list", () => {
    localStorage.setItem(`urara-desktop.draft.${DID}`, "old draft");

    loadDrafts(DID);

    expect(draftsState.items).toHaveLength(1);
    expect(draftsState.items[0]?.text).toBe("old draft");
    expect(draftsState.activeId).toBe(draftsState.items[0]?.id);
    expect(localStorage.getItem(`urara-desktop.draft.${DID}`)).toBeNull();
    expect(localStorage.getItem(`urara-desktop.drafts.${DID}`)).toContain(
      "old draft",
    );
  });

  it("upserts, selects, and persists multiple drafts per account", () => {
    loadDrafts(DID);
    const first = newDraftId();
    const second = newDraftId();
    upsertDraft(DID, first, { text: "First" }, 100);
    upsertDraft(DID, second, { text: "Second", poll: null }, 200);

    expect(draftsState.items).toHaveLength(2);
    expect(draftsState.activeId).toBe(second);

    setActiveDraft(DID, first);
    expect(draftsState.activeId).toBe(first);

    clearDraftsState();
    loadDrafts(DID);
    expect(draftsState.items.map((entry) => entry.text)).toEqual([
      "First",
      "Second",
    ]);
    expect(draftsState.activeId).toBe(first);
    expect(draftsState.items[0]?.updatedAt).toBe(100);
  });

  it("updates an existing draft in place and removes entries", () => {
    loadDrafts(DID);
    const id = newDraftId();
    upsertDraft(DID, id, { text: "Draft" }, 100);
    upsertDraft(DID, id, { text: "Edited" }, 200);

    expect(draftsState.items).toHaveLength(1);
    expect(draftsState.items[0]?.text).toBe("Edited");

    removeDraft(DID, id);

    expect(draftsState.items).toEqual([]);
    expect(draftsState.activeId).toBeNull();
  });
});
