export interface ExternalEmbedPlayer {
  embedUrl: string;
  aspectRatio: number;
}

const YOUTUBE_ID = /^[A-Za-z0-9_-]{11}$/;
const DEFAULT_ASPECT_RATIO = 16 / 9;

function watchQueryId(query: string): string | null {
  for (const param of query.split("&")) {
    const eq = param.indexOf("=");
    if (eq > 0 && param.slice(0, eq) === "v") {
      return param.slice(eq + 1);
    }
  }
  return null;
}

function youtubeVideoId(host: string, segments: string[], query: string) {
  let raw: string | null | undefined;
  if (host === "youtu.be") {
    raw = segments[0];
  } else if (host === "youtube.com" || host === "music.youtube.com") {
    if (segments[0] === "watch") {
      raw = watchQueryId(query);
    } else if (
      segments[0] === "shorts" ||
      segments[0] === "live" ||
      segments[0] === "embed"
    ) {
      raw = segments[1];
    }
  }
  return raw && YOUTUBE_ID.test(raw) ? raw : null;
}

/**
 * Resolve an external URL to a provider embed when one is known.
 * Ported from Urara's Android `ExternalEmbedPlayer.kt`.
 */
export function extractExternalEmbedPlayer(
  rawUrl: string,
): ExternalEmbedPlayer | null {
  let url: URL;
  try {
    url = new URL(rawUrl);
  } catch {
    return null;
  }
  const host = url.hostname
    .toLowerCase()
    .replace(/^www\./, "")
    .replace(/^m\./, "");
  const segments = url.pathname.split("/").filter(Boolean);

  const youtubeId = youtubeVideoId(host, segments, url.search.replace(/^\?/, ""));
  if (youtubeId) {
    return {
      embedUrl: `https://www.youtube-nocookie.com/embed/${youtubeId}?autoplay=1&playsinline=1`,
      aspectRatio: DEFAULT_ASPECT_RATIO,
    };
  }

  switch (host) {
    case "vimeo.com": {
      const id = segments[0] && /^\d+$/.test(segments[0]) ? segments[0] : null;
      if (!id) return null;
      return {
        embedUrl: `https://player.vimeo.com/video/${id}?autoplay=1`,
        aspectRatio: DEFAULT_ASPECT_RATIO,
      };
    }
    case "twitch.tv": {
      const parent =
        typeof window !== "undefined" && window.location.hostname
          ? window.location.hostname
          : "localhost";
      if (segments[0] === "videos" && segments[1] && /^\d+$/.test(segments[1])) {
        return {
          embedUrl: `https://player.twitch.tv/?video=${segments[1]}&parent=${encodeURIComponent(parent)}&autoplay=true`,
          aspectRatio: DEFAULT_ASPECT_RATIO,
        };
      }
      if (segments.length === 1) {
        return {
          embedUrl: `https://player.twitch.tv/?channel=${encodeURIComponent(segments[0])}&parent=${encodeURIComponent(parent)}&autoplay=true`,
          aspectRatio: DEFAULT_ASPECT_RATIO,
        };
      }
      return null;
    }
    case "open.spotify.com": {
      const type = segments[0];
      const id = segments[1];
      if (
        !type ||
        !id ||
        !["track", "album", "playlist", "episode"].includes(type)
      ) {
        return null;
      }
      return {
        embedUrl: `https://open.spotify.com/embed/${type}/${id}`,
        aspectRatio: DEFAULT_ASPECT_RATIO,
      };
    }
    case "music.apple.com": {
      if (segments.length < 3) return null;
      return {
        embedUrl: `https://embed.music.apple.com${url.pathname}${url.search}`,
        aspectRatio: DEFAULT_ASPECT_RATIO,
      };
    }
    case "soundcloud.com": {
      if (segments.length < 2) return null;
      return {
        embedUrl: `https://w.soundcloud.com/player/?url=${encodeURIComponent(rawUrl)}&auto_play=true`,
        aspectRatio: DEFAULT_ASPECT_RATIO,
      };
    }
    default:
      return null;
  }
}
