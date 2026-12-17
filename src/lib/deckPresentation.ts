import type { DeckColumn } from "$lib/deck.svelte";
import { t } from "$lib/i18n.svelte";
import { savedFeeds } from "$lib/savedFeeds.svelte";
import { savedLists } from "$lib/savedLists.svelte";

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
    case "feed": {
      const saved = savedFeeds.items
        .find((feed) => feed.uri === column.target)
        ?.title.trim();
      return column.title?.trim() || saved || t("deck.customFeed");
    }
    case "author":
      return column.title?.trim() || t("deck.myPosts");
    case "list": {
      const saved = savedLists.items
        .find((list) => list.uri === column.target)
        ?.name.trim();
      return column.title?.trim() || saved || t("nav.lists");
    }
    case "notifications":
      return t("nav.notifications");
    case "messages":
      return t("nav.messages");
    case "search":
      return t("nav.search");
    case "profile":
      return column.title?.trim() || t("profile.title");
    case "thread":
      return column.title?.trim() || t("thread.title");
  }
}
