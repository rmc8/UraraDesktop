import { describe, expect, it } from "vitest";
import { extractExternalEmbedPlayer } from "$lib/domain/externalPlayer";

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

  it("resolves Spotify including locale-prefixed links", () => {
    expect(
      extractExternalEmbedPlayer("https://open.spotify.com/track/abc123")
        ?.embedUrl,
    ).toBe("https://open.spotify.com/embed/track/abc123");
    expect(
      extractExternalEmbedPlayer(
        "https://open.spotify.com/intl-ja/album/abc123",
      )?.embedUrl,
    ).toBe("https://open.spotify.com/embed/album/abc123");
  });

  it("resolves Vimeo videos, hashes, and channel paths", () => {
    expect(
      extractExternalEmbedPlayer("https://vimeo.com/123456")?.embedUrl,
    ).toBe("https://player.vimeo.com/video/123456?autoplay=1");
    expect(
      extractExternalEmbedPlayer("https://vimeo.com/123456/abcdef12")?.embedUrl,
    ).toBe("https://player.vimeo.com/video/123456?h=abcdef12&autoplay=1");
    expect(
      extractExternalEmbedPlayer(
        "https://vimeo.com/channels/staffpicks/123456",
      )?.embedUrl,
    ).toBe("https://player.vimeo.com/video/123456?autoplay=1");
  });

  it("resolves Twitch channels, videos, and clips", () => {
    expect(
      extractExternalEmbedPlayer("https://www.twitch.tv/example")?.embedUrl,
    ).toContain("https://player.twitch.tv/?channel=example&parent=");
    expect(
      extractExternalEmbedPlayer("https://twitch.tv/videos/123456")?.embedUrl,
    ).toContain("https://player.twitch.tv/?video=123456&parent=");
    expect(
      extractExternalEmbedPlayer("https://clips.twitch.tv/ExampleClip")?.embedUrl,
    ).toContain("https://clips.twitch.tv/embed?clip=ExampleClip&parent=");
    expect(
      extractExternalEmbedPlayer("https://twitch.tv/example/clip/ExampleClip")
        ?.embedUrl,
    ).toContain("https://clips.twitch.tv/embed?clip=ExampleClip&parent=");
  });

  it("resolves Apple Music and SoundCloud", () => {
    expect(
      extractExternalEmbedPlayer(
        "https://music.apple.com/us/album/test/123?i=456",
      )?.embedUrl,
    ).toBe("https://embed.music.apple.com/us/album/test/123?i=456");
    expect(
      extractExternalEmbedPlayer(
        "https://geo.music.apple.com/jp/album/test/123",
      )?.embedUrl,
    ).toBe("https://embed.music.apple.com/jp/album/test/123");
    expect(
      extractExternalEmbedPlayer(
        "https://soundcloud.com/artist/track",
      )?.embedUrl,
    ).toContain("https://w.soundcloud.com/player/?url=");
  });

  it("resolves Bluemotion video embeds", () => {
    expect(
      extractExternalEmbedPlayer("https://www.bluemotion.app/video/abc123")
        ?.embedUrl,
    ).toBe("https://www.bluemotion.app/embed/video/abc123");
    expect(
      extractExternalEmbedPlayer("https://bluemotion.app/about"),
    ).toBeNull();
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
