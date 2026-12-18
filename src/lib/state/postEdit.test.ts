import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { auth } from "$lib/state/auth.svelte";
import {
  clearCompose,
  composeState,
  openReply,
} from "$lib/state/compose.svelte";
import { closeEditPost, savePostEdit } from "$lib/state/postEdit.svelte";
import type { TimelinePost } from "$lib/domain/post";

const post: TimelinePost = {
  id: "at://did:plc:alice/app.bsky.feed.post/p1",
  cid: "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
  author: {
    did: "did:plc:alice",
    name: "Alice",
    handle: "alice.test",
    initial: "A",
    tone: "teal",
  },
  createdAt: "2026-01-01T00:00:00.000Z",
  text: "Hello",
  stats: { replies: 0, reposts: 0, likes: 0 },
};

describe("post edit", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    clearCompose();
    closeEditPost();
    Reflect.set(window, "__TAURI_INTERNALS__", {});
    auth.status = "ready";
    auth.selection = 1;
  });

  afterEach(() => {
    Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
    auth.status = "idle";
    auth.selection = 0;
    clearCompose();
    closeEditPost();
  });

  it("updates the reply target when an edited post is saved", async () => {
    openReply(post);
    invokeMock.mockImplementation((command: string) => {
      if (command === "edit_post") {
        return Promise.resolve({ uri: post.id, cid: "bafyreiedited" });
      }
      return Promise.resolve({ posts: [], cursor: null });
    });

    const ok = await savePostEdit(post, " Edited ", ["ja"], [], []);

    expect(ok).toBe(true);
    expect(composeState.target?.text).toBe("Edited");
    expect(composeState.target?.cid).toBe("bafyreiedited");
    expect(composeState.target?.langs).toEqual(["ja"]);
  });
});
