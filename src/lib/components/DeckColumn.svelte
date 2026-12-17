<script lang="ts">
  import { untrack } from "svelte";
  import DeckColumnHeader from "./DeckColumnHeader.svelte";
  import PostCard from "./PostCard.svelte";
  import TimelineLoadMore from "./TimelineLoadMore.svelte";
  import TimelineState from "./TimelineState.svelte";
  import { auth } from "$lib/auth.svelte";
  import { columnWidth, type DeckColumnSettings, type DeckFeedColumn } from "$lib/deck.svelte";
  import { displayColumnTitle } from "$lib/deckPresentation";
  import { getDemoPosts } from "$lib/demo";
  import { t } from "$lib/i18n.svelte";
  import type { TimelinePost } from "$lib/post";
  import { actionFor } from "$lib/postActions.svelte";
  import { savedFeeds } from "$lib/savedFeeds.svelte";
  import { savedLists } from "$lib/savedLists.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/scrollMemory";
  import {
    loadColumnTimeline,
    refreshColumnTimeline,
    timelineForColumn,
  } from "$lib/timeline.svelte";

  let {
    column,
    index,
    preview = false,
  }: { column: DeckFeedColumn; index: number; preview?: boolean } = $props();

  const state = $derived(preview ? null : timelineForColumn(column.id));

  $effect(() => {
    const status = auth.status;
    if (preview || !state || status !== "ready") return;
    if (state.status === "idle") {
      untrack(() => void loadColumnTimeline(column.id));
    }
  });

  const title = $derived.by(() => {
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
        const savedTitle =
          displayColumnTitle(column.title) ||
          displayColumnTitle(
            savedFeeds.items.find((feed) => feed.uri === column.target)?.title,
          );
        return savedTitle || t("deck.customFeed");
      }
      case "author":
        return displayColumnTitle(column.title) || t("deck.posts");
      case "list": {
        const savedTitle =
          displayColumnTitle(column.title) ||
          displayColumnTitle(
            savedLists.items.find((list) => list.uri === column.target)?.name,
          );
        return savedTitle || t("nav.lists");
      }
      case "author-likes":
        return displayColumnTitle(column.title) || t("deck.likes");
      case "author-media":
        return displayColumnTitle(column.title) || t("deck.myMedia");
      case "author-replies":
        return displayColumnTitle(column.title) || t("deck.replies");
      case "author-reposts":
        return displayColumnTitle(column.title) || t("deck.reposts");
    }
  });

  function filterPosts(
    posts: TimelinePost[],
    settings: DeckColumnSettings | undefined,
  ): TimelinePost[] {
    if (!settings) return posts;
    return posts.filter((post) => {
      if (settings.hideReplies && post.isReply) return false;
      if (settings.hideReposts && post.isRepost) return false;
      return true;
    });
  }

  function postsFor(column: DeckFeedColumn): TimelinePost[] {
    if (!preview) {
      const posts = timelineForColumn(column.id).posts;
      const bookmarked =
        column.kind === "bookmarks"
          ? posts.filter((post) => actionFor(post).bookmarked)
          : posts;
      return filterPosts(bookmarked, column.settings);
    }
    const demo = getDemoPosts();
    const bookmarked =
      column.kind === "bookmarks"
        ? demo.filter((post) => actionFor(post).bookmarked)
        : demo;
    return filterPosts(bookmarked, column.settings);
  }

  const posts = $derived(postsFor(column));
  const width = $derived(columnWidth(column));
  const scrollKey = $derived(
    accountScrollKey(auth.account?.did, `column:${column.id}`),
  );

  function refresh() {
    if (preview) return;
    if (timelineForColumn(column.id).status === "ready") {
      void refreshColumnTimeline(column.id);
    } else {
      void loadColumnTimeline(column.id);
    }
  }
</script>

<div
  data-column-id={column.id}
  style={`width:${width}px;min-width:${width}px`}
  class="flex shrink-0 flex-col border-r border-line last:border-r-0"
>
  <DeckColumnHeader
    {column}
    {index}
    {title}
    count={posts.length}
    {preview}
    refresh={refresh}
    refreshing={!preview && state?.status === "loading"}
  />

  <div
    use:scrollMemory={scrollKey}
    class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto"
  >
    {#if !preview && state && (state.status === "idle" || state.status === "loading")}
      <TimelineState loading message={t("timeline.loading")} />
    {:else if !preview && state && state.status === "error"}
      <TimelineState
        message={t("timeline.error", {
          detail: state.error?.detail ?? "",
        })}
        onRetry={() => void loadColumnTimeline(column.id)}
      />
    {:else if posts.length === 0}
      <p class="px-4 py-8 text-sm text-ink-faint">{t("deck.empty")}</p>
    {:else}
      <div>
        {#each posts as post (post.id)}
          <PostCard {post} compact />
        {/each}
      </div>
      {#if !preview}
        <TimelineLoadMore columnId={column.id} compact />
      {/if}
    {/if}
  </div>
</div>
