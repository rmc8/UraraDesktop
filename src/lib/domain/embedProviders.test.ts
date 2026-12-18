import { describe, expect, it } from "vitest";
import {
  extractGiphy,
  extractKlipy,
  extractPollUrl,
  extractTenor,
  extractXPost,
} from "$lib/domain/embedProviders";

describe("embedProviders", () => {
  it("extracts X/Twitter status ids", () => {
    expect(extractXPost("https://x.com/alice/status/1234567890")).toEqual({
      id: "1234567890",
    });
    expect(
      extractXPost("https://www.twitter.com/alice/status/42?s=20"),
    ).toEqual({ id: "42" });
    expect(extractXPost("https://x.com/alice")).toBeNull();
    expect(extractXPost("https://x.com/alice/status/not-a-number")).toBeNull();
  });

  it("extracts Giphy ids from share and media URLs", () => {
    expect(
      extractGiphy("https://giphy.com/gifs/funny-cat-abc123")?.imageUrl,
    ).toBe("https://i.giphy.com/media/abc123/200.webp");
    expect(
      extractGiphy("https://media.giphy.com/media/xyz789/giphy.gif")
        ?.imageUrl,
    ).toBe("https://i.giphy.com/media/xyz789/200.webp");
    expect(extractGiphy("https://example.com/abc123")).toBeNull();
  });

  it("resolves Tenor and Klipy looping media", () => {
    const tenor = extractTenor(
      "https://media.tenor.com/AAAACabcdef/tenor.gif?ww=320&hh=180",
    );
    expect(tenor?.width).toBe(320);
    expect(tenor?.height).toBe(180);
    expect(tenor?.mp4Url).toBe(
      "https://media.tenor.com/AAAP1abcdef/tenor.mp4",
    );

    const klipy = extractKlipy(
      "https://static.klipy.com/media/old.gif?mp4=new&ww=300&hh=200",
    );
    expect(klipy?.width).toBe(300);
    expect(klipy?.mp4Url).toBe("https://static.klipy.com/media/new.mp4");
    expect(extractKlipy("https://example.com/old.gif?mp4=new")).toBeNull();
  });

  it("extracts TOKIMEKI Poll record URIs", () => {
    expect(
      extractPollUrl(
        "https://poll.tokimeki.tech/p/did:plc:alice/3kabc?options=4",
      ),
    ).toEqual({
      did: "did:plc:alice",
      rkey: "3kabc",
      uri: "at://did:plc:alice/tech.tokimeki.poll.poll/3kabc",
    });
    expect(
      extractPollUrl("https://poll.tokimeki.blue/p/did:plc:alice/3kabc"),
    ).not.toBeNull();
    expect(extractPollUrl("https://poll.tokimeki.tech/other")).toBeNull();
    expect(extractPollUrl("https://example.com/p/did:plc:alice/3kabc")).toBeNull();
  });
});
