import type { TimelinePost } from "$lib/domain/post";
import type {
  ContentSettings,
  MutedWord,
} from "$lib/domain/settingsModel";

export interface PostFilterOptions {
  mutedWords?: readonly MutedWord[] | null;
  contentSettings?: ContentSettings | null;
  hiddenPosts?: readonly string[] | null;
  /** Device-local keyword rules layered on top of server muted words. */
  localMutedKeywords?: readonly string[] | null;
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
  if (
    post.labels?.some(
      (label) => labelVisibility(options.contentSettings, label) === "hide",
    )
  ) {
    return true;
  }
  return false;
}
