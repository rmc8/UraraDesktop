export interface XPostInfo {
  id: string;
}

export interface GiphyMedia {
  imageUrl: string;
}

export interface LoopMedia {
  url: string;
  mp4Url: string | null;
  width: number | null;
  height: number | null;
}

export interface PollUrlInfo {
  did: string;
  rkey: string;
  uri: string;
}

function parseHttpUrl(uri: string): URL | null {
  try {
    const url = new URL(uri);
    return url.protocol === "http:" || url.protocol === "https:" ? url : null;
  } catch {
    return null;
  }
}

function normalizedHost(url: URL): string {
  return url.hostname
    .toLowerCase()
    .replace(/^www\./, "")
    .replace(/^mobile\./, "");
}

function dimension(search: URLSearchParams, name: string): number | null {
  const raw = search.get(name);
  if (!raw) return null;
  const value = Number.parseInt(raw, 10);
  return Number.isFinite(value) && value > 0 ? value : null;
}

/** Resolve a twitter.com / x.com status URL to the numeric post id. */
export function extractXPost(uri: string): XPostInfo | null {
  const url = parseHttpUrl(uri);
  if (!url) return null;
  const host = normalizedHost(url);
  if (host !== "x.com" && host !== "twitter.com") return null;
  const segments = url.pathname.split("/").filter(Boolean);
  const statusIndex = segments.indexOf("status");
  const id = statusIndex >= 0 ? segments[statusIndex + 1] : undefined;
  return id && /^\d+$/.test(id) ? { id } : null;
}

/** Resolve a Giphy share or media URL to an animated preview URL. */
export function extractGiphy(uri: string): GiphyMedia | null {
  const url = parseHttpUrl(uri);
  if (!url) return null;
  const host = url.hostname
    .toLowerCase()
    .replace(/^www\./, "")
    .replace(/^m\./, "");
  const segments = url.pathname.split("/").filter(Boolean);
  let id: string | undefined;

  if (host === "giphy.com") {
    const gifsIndex = segments.indexOf("gifs");
    if (gifsIndex >= 0 && segments[gifsIndex + 1]) {
      id = segments[gifsIndex + 1].split("-").pop();
    } else if (segments[0] === "embed" && segments[1]) {
      id = segments[1].split("-").pop();
    }
  } else if (
    host === "media.giphy.com" ||
    host === "i.giphy.com" ||
    /^media\d*\.giphy\.com$/.test(host)
  ) {
    const mediaIndex = segments.indexOf("media");
    if (mediaIndex >= 0 && segments[mediaIndex + 1]) {
      id = segments[mediaIndex + 1].split("-").pop();
    } else if (segments.length > 0) {
      id = segments[segments.length - 1]
        .replace(/\.[A-Za-z0-9]+$/, "")
        .split("-")
        .pop();
    }
  }

  if (!id || !/^[A-Za-z0-9_-]+$/.test(id)) return null;
  return {
    imageUrl: `https://i.giphy.com/media/${encodeURIComponent(id)}/200.webp`,
  };
}

/** Resolve a direct Tenor media URL to a looping MP4 when derivable. */
export function extractTenor(uri: string): LoopMedia | null {
  const url = parseHttpUrl(uri);
  if (!url || url.hostname.toLowerCase() !== "media.tenor.com") return null;
  const width = dimension(url.searchParams, "ww");
  const height = dimension(url.searchParams, "hh");
  const clean = new URL(url);
  clean.search = "";
  let mp4Url: string | null = null;
  if (/\.gif$/i.test(clean.pathname)) {
    const mp4 = new URL(clean);
    mp4.pathname = mp4.pathname
      .replace(/\.gif$/i, ".mp4")
      .replace(/AAAAC/g, "AAAP1");
    mp4Url = mp4.toString();
  } else if (/\.mp4$/i.test(clean.pathname)) {
    mp4Url = clean.toString();
  }
  return { url: url.toString(), mp4Url, width, height };
}

/** Resolve a Klipy media URL to a looping MP4 when the slug is present. */
export function extractKlipy(uri: string): LoopMedia | null {
  const url = parseHttpUrl(uri);
  if (!url) return null;
  const host = url.hostname.toLowerCase();
  if (host !== "klipy.com" && !host.endsWith(".klipy.com")) return null;
  const width = dimension(url.searchParams, "ww");
  const height = dimension(url.searchParams, "hh");
  const slug = url.searchParams.get("mp4");
  let mp4Url: string | null = null;
  if (slug && /^[A-Za-z0-9_-]+$/.test(slug)) {
    const clean = new URL(url);
    clean.search = "";
    if (/\.gif$/i.test(clean.pathname)) {
      clean.pathname = clean.pathname.replace(
        /[^/]+\.gif$/i,
        `${slug}.mp4`,
      );
      mp4Url = clean.toString();
    }
  }
  return { url: url.toString(), mp4Url, width, height };
}

/** Resolve a TOKIMEKI Poll share URL to its poll record URI. */
export function extractPollUrl(uri: string): PollUrlInfo | null {
  const url = parseHttpUrl(uri);
  if (!url) return null;
  const host = url.hostname.toLowerCase().replace(/^www\./, "");
  if (host !== "poll.tokimeki.tech" && host !== "poll.tokimeki.blue") {
    return null;
  }
  const match = url.pathname.match(/^\/p\/([^/]+)\/([^/]+)\/?$/);
  if (!match) return null;
  let did: string;
  let rkey: string;
  try {
    did = decodeURIComponent(match[1]);
    rkey = decodeURIComponent(match[2]);
  } catch {
    return null;
  }
  if (!did.startsWith("did:") || did.includes("/") || !rkey || rkey.includes("/")) {
    return null;
  }
  return { did, rkey, uri: `at://${did}/tech.tokimeki.poll.poll/${rkey}` };
}
