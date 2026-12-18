import type { TimelinePost } from "$lib/domain/post";
import type {
  ContentSettings,
  MutedWord,
} from "$lib/domain/settingsModel";

export interface ModerationActorRef {
  did?: string | null;
  handle?: string | null;
}

export interface PostFilterOptions {
  mutedWords?: readonly MutedWord[] | null;
  contentSettings?: ContentSettings | null;
  hiddenPosts?: readonly string[] | null;
  /** Device-local keyword rules layered on top of server muted words. */
  localMutedKeywords?: readonly string[] | null;
  /** Device-local regular expression mute rules. */
  localMutedRegexes?: readonly string[] | null;
  /** Actor handles or DIDs whose reposts are hidden. */
  repostMutedActors?: readonly string[] | null;
  /** Allowed post languages; empty means no filtering. */
  contentLanguages?: readonly string[] | null;
  /** Optimistic flag from the post action overlay. */
  hidden?: boolean;
}

function postSearchText(post: TimelinePost): string {
  const parts = [post.text];
  const embed = post.embed;
  if (embed?.kind === "record" && embed.record) parts.push(embed.record.text);
  if (embed?.kind === "recordWithMedia" && embed.record) {
    parts.push(embed.record.text);
  }
  return parts.join("\n").toLocaleLowerCase();
}

function tagValues(post: TimelinePost): string[] {
  const tags: string[] = [];
  for (const facet of post.facets ?? []) {
    if (facet.kind === "tag") {
      tags.push(facet.tag.replace(/^#/, "").toLocaleLowerCase());
    }
  }
  return tags;
}

/** Whether the post matches any of the account's muted words. */
export function matchesMutedWord(
  post: TimelinePost,
  words: readonly MutedWord[] | null | undefined,
): boolean {
  if (!words || words.length === 0) return false;
  const haystack = postSearchText(post);
  const tags = tagValues(post);
  for (const word of words) {
    const value = word.value.trim().toLocaleLowerCase();
    if (!value) continue;
    const targets = word.targets?.length ? word.targets : ["content"];
    if (targets.includes("content") && haystack.includes(value)) return true;
    if (targets.includes("tag")) {
      const plain = value.replace(/^#/, "");
      if (tags.includes(plain) || haystack.includes(`#${plain}`)) return true;
    }
  }
  return false;
}

/** Whether the post text matches any of the local keyword rules. */
export function matchesLocalKeyword(
  post: TimelinePost,
  keywords: readonly string[] | null | undefined,
): boolean {
  if (!keywords || keywords.length === 0) return false;
  const haystack = postSearchText(post);
  for (const raw of keywords) {
    const value = raw.trim().toLocaleLowerCase();
    if (value && haystack.includes(value)) return true;
  }
  return false;
}

/** Whether the post text matches any local regular expression rule. */
export function matchesLocalRegex(
  post: TimelinePost,
  patterns: readonly string[] | null | undefined,
): boolean {
  if (!patterns || patterns.length === 0) return false;
  const haystack = postSearchText(post);
  for (const raw of patterns) {
    const value = raw.trim();
    if (!value) continue;
    try {
      if (new RegExp(value, "iu").test(haystack)) return true;
    } catch {
      // Ignore patterns that no longer compile.
    }
  }
  return false;
}

/** Whether a repost was made by one of the muted reposter actors. */
export function isRepostMuted(
  post: TimelinePost,
  actors: readonly string[] | null | undefined,
): boolean {
  if (!post.isRepost || !actors || actors.length === 0) return false;
  const reposter = post.repostedBy
    ?.trim()
    .replace(/^@/, "")
    .toLocaleLowerCase();
  if (!reposter) return false;
  return actors.some(
    (actor) =>
      actor.trim().replace(/^@/, "").toLocaleLowerCase() === reposter,
  );
}

/** Whether a post passes the selected content language filter. */
export function passesContentLanguages(
  post: TimelinePost,
  languages: readonly string[] | null | undefined,
): boolean {
  if (!languages || languages.length === 0) return true;
  if (!post.langs || post.langs.length === 0) return true;
  const normalized = languages.map((lang) => lang.toLocaleLowerCase());
  return post.langs.some((lang) => {
    const value = lang.toLocaleLowerCase();
    const base = value.split("-")[0] ?? value;
    return normalized.some(
      (allowed) => value === allowed || base === allowed.split("-")[0],
    );
  });
}

function normalizedHandle(value: string | null | undefined): string {
  return value?.trim().replace(/^@/, "").toLocaleLowerCase() ?? "";
}

/** Whether a post is authored or reposted by a muted or blocked account. */
export function isFromModeratedActor(
  post: TimelinePost,
  mutedActors?: readonly ModerationActorRef[] | null,
  blockedActors?: readonly ModerationActorRef[] | null,
): boolean {
  const authorDid = post.author.did?.trim().toLocaleLowerCase();
  const authorHandle = normalizedHandle(post.author.handle);
  const reposterHandle = normalizedHandle(post.repostedBy);
  const matches = (actor: ModerationActorRef): boolean => {
    const did = actor.did?.trim().toLocaleLowerCase();
    if (did && authorDid && did === authorDid) return true;
    const handle = normalizedHandle(actor.handle);
    if (!handle) return false;
    if (authorHandle === handle) return true;
    return Boolean(reposterHandle && reposterHandle === handle);
  };
  return (
    (mutedActors?.some(matches) ?? false) ||
    (blockedActors?.some(matches) ?? false)
  );
}

/** Drop posts from muted or blocked accounts, including their reposts. */
export function filterModeratedPosts(
  posts: readonly TimelinePost[],
  mutedActors?: readonly ModerationActorRef[] | null,
  blockedActors?: readonly ModerationActorRef[] | null,
): TimelinePost[] {
  if (!mutedActors?.length && !blockedActors?.length) return [...posts];
  return posts.filter(
    (post) => !isFromModeratedActor(post, mutedActors, blockedActors),
  );
}

function labelVisibility(
  settings: ContentSettings | null | undefined,
  label: string,
): string {
  if (!settings) return "show";
  return (
    settings.labels.find((item) => item.label === label)?.visibility ?? "show"
  );
}

/** The label that should warn before showing the post, if any. */
export function contentWarningLabel(
  post: TimelinePost,
  settings: ContentSettings | null | undefined,
): string | null {
  if (!post.labels?.length) return null;
  for (const label of post.labels) {
    if (labelVisibility(settings, label) === "warn") return label;
  }
  return null;
}

/** Whether the post should be hidden by the account's filters. */
export function isPostHidden(
  post: TimelinePost,
  options: PostFilterOptions,
): boolean {
  if (options.hidden) return true;
  if (options.hiddenPosts?.includes(post.id)) return true;
  if (matchesMutedWord(post, options.mutedWords)) return true;
  if (matchesLocalKeyword(post, options.localMutedKeywords)) return true;
  if (matchesLocalRegex(post, options.localMutedRegexes)) return true;
  if (isRepostMuted(post, options.repostMutedActors)) return true;
  if (!passesContentLanguages(post, options.contentLanguages)) return true;
  if (
    post.labels?.some(
      (label) => labelVisibility(options.contentSettings, label) === "hide",
    )
  ) {
    return true;
  }
  return false;
}
