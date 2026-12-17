import { describe, expect, it } from "vitest";
import { extractExternalEmbedPlayer } from "$lib/externalPlayer";

describe("extractExternalEmbedPlayer", () => {
  it("resolves YouTube watch, short, and shorts URLs", () => {
    const id = "dQw4w9WgXcQ";
    for (const url of [
      `https://www.youtube.com/watch?v=${id}`,
      `https://youtu.be/${id}`,
      `https://m.youtube.com/shorts/${id}`,
    ]) {
      expect(extractExternalEmbedPlayer(url)?.embedUrl).toBe(
        `https://www.youtube-nocookie.com/embed/${id}?autoplay=1&playsinline=1`,
      );
    }
  });

  it("resolves Spotify, Vimeo, Apple Music, and SoundCloud", () => {
    expect(
      extractExternalEmbedPlayer("https://open.spotify.com/track/abc123")
        ?.embedUrl,
    ).toBe("https://open.spotify.com/embed/track/abc123");
    expect(
      extractExternalEmbedPlayer("https://vimeo.com/123456")?.embedUrl,
    ).toBe("https://player.vimeo.com/video/123456?autoplay=1");
    expect(
      extractExternalEmbedPlayer(
        "https://music.apple.com/us/album/test/123?i=456",
      )?.embedUrl,
    ).toBe("https://embed.music.apple.com/us/album/test/123?i=456");
    expect(
      extractExternalEmbedPlayer(
        "https://soundcloud.com/artist/track",
      )?.embedUrl,
    ).toContain("https://w.soundcloud.com/player/?url=");
  });

  it("ignores unknown or malformed providers", () => {
    expect(extractExternalEmbedPlayer("https://example.com/post")).toBeNull();
    expect(
      extractExternalEmbedPlayer("https://www.youtube.com/watch?v=short"),
    ).toBeNull();
    expect(extractExternalEmbedPlayer("not a url")).toBeNull();
    expect(
      extractExternalEmbedPlayer("https://open.spotify.com/artist/abc"),
    ).toBeNull();
  });
});
