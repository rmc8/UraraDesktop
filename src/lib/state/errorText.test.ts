import { describe, expect, it } from "vitest";
import { errorCodeKey } from "$lib/domain/errors";
import { errorText } from "$lib/state/errorText";

describe("errorText", () => {
  it("maps known error codes to translation keys", () => {
    expect(errorCodeKey("chatNotFollowedBySender")).toBe(
      "chat.error.notFollowedBySender",
    );
    expect(errorCodeKey("chat")).toBeNull();
  });

  it("uses a code-specific translation instead of the raw detail", () => {
    const text = errorText("messages.startError", {
      code: "chatNotFollowedBySender",
      detail: "xrpc response error: 400 NotFollowedBySender",
    });
    expect(text).toContain("only accepts messages from people it follows");
    expect(text).not.toContain("xrpc");
  });

  it("falls back to the base key with the technical detail", () => {
    const text = errorText("messages.startError", {
      code: "chat",
      detail: "boom",
    });
    expect(text).toContain("boom");
  });
});
