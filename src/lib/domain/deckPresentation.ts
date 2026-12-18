import type { DeckColumn } from "$lib/domain/deckModel";
import { t } from "$lib/state/i18n.svelte";
import { savedFeeds } from "$lib/state/savedFeeds.svelte";
import { savedLists } from "$lib/state/savedLists.svelte";

/**
 * Column titles must not leak raw AT-URIs when a feed generator could not be
 * resolved; callers fall back to a localized label instead.
 */
export function displayColumnTitle(
  title: string | null | undefined,
): string {
  const trimmed = title?.trim() ?? "";
  return trimmed.startsWith("at://") ? "" : trimmed;
}

/** User-facing title for a deck column, shared by sidebar and manage dialog. */
export function deckColumnTitle(column: DeckColumn): string {
  switch (column.kind) {
    case "following":
      return t("tabs.following");
    case "discover":
      return t("tabs.discover");
    case "bookmarks":
      return t("nav.bookmarks");
    case "likes":
      return t("deck.likes");
    case "media":
      return t("deck.myMedia");
    case "replies":
      return t("deck.replies");
    case "reposts":
      return t("deck.reposts");
    case "feed": {
      const saved = savedFeeds.items.find(
        (feed) => feed.uri === column.target,
      )?.title;
      return (
        displayColumnTitle(column.title) ||
        displayColumnTitle(saved) ||
        t("deck.customFeed")
      );
    }
    case "author":
      return displayColumnTitle(column.title) || t("deck.posts");
    case "list": {
      const saved = savedLists.items.find(
        (list) => list.uri === column.target,
      )?.name;
      return (
        displayColumnTitle(column.title) ||
        displayColumnTitle(saved) ||
        t("nav.lists")
      );
    }
    case "author-likes":
      return displayColumnTitle(column.title) || t("deck.likes");
    case "author-media":
      return displayColumnTitle(column.title) || t("deck.myMedia");
    case "author-replies":
      return displayColumnTitle(column.title) || t("deck.replies");
    case "author-reposts":
      return displayColumnTitle(column.title) || t("deck.reposts");
    case "notifications":
      return t("nav.notifications");
    case "messages":
      return t("nav.messages");
    case "search":
      return displayColumnTitle(column.title) || t("nav.search");
    case "profile":
      return displayColumnTitle(column.title) || t("profile.title");
    case "thread":
      return displayColumnTitle(column.title) || t("thread.title");
  }
}
