import { describe, expect, it } from "vitest";
import { detectImageMime, isMp4Signature } from "$lib/domain/mediaValidation";

describe("media validation", () => {
  it("detects PNG, JPEG, and WebP signatures", () => {
    expect(
      detectImageMime(new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])),
    ).toBe("image/png");
    expect(detectImageMime(new Uint8Array([0xff, 0xd8, 0xff, 0xe0]))).toBe(
      "image/jpeg",
    );
    const webp = new Uint8Array(16);
    webp.set([0x52, 0x49, 0x46, 0x46], 0);
    webp.set([0x57, 0x45, 0x42, 0x50], 8);
    expect(detectImageMime(webp)).toBe("image/webp");
  });

  it("rejects text and truncated signatures", () => {
    expect(detectImageMime(new TextEncoder().encode("not an image"))).toBeNull();
    expect(detectImageMime(new Uint8Array([0x89, 0x50, 0x4e, 0x47]))).toBeNull();
    expect(detectImageMime(new Uint8Array())).toBeNull();
  });

  it("detects an MP4 ftyp box", () => {
    const mp4 = new TextEncoder().encode("\0\0\0\x18ftypmp42");
    expect(isMp4Signature(mp4)).toBe(true);
    expect(isMp4Signature(new TextEncoder().encode("not a video"))).toBe(false);
  });
});
