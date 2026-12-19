<script lang="ts">
  import { tick, untrack } from "svelte";
  import ArrowUp from "@lucide/svelte/icons/arrow-up";
  import DeckColumnHeader from "./DeckColumnHeader.svelte";
  import LazyPostCard from "../post/LazyPostCard.svelte";
  import MediaGallery from "./MediaGallery.svelte";
  import TimelineLoadMore from "../post/TimelineLoadMore.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { auth } from "$lib/state/auth.svelte";
  import {
    columnWidth,
    type DeckFeedColumn,
  } from "$lib/domain/deckModel";
  import { filterColumnPosts } from "$lib/domain/deckFilters";
  import { filterModeratedPosts } from "$lib/domain/postFilter";
  import { filterUnfollowedReplies } from "$lib/domain/replyFilter";
  import { moderationUi } from "$lib/state/moderation.svelte";
  import { displayColumnTitle } from "$lib/domain/deckPresentation";
  import { t } from "$lib/state/i18n.svelte";
  import type { TimelinePost } from "$lib/domain/post";
  import { actionFor } from "$lib/state/postActions.svelte";
  import { savedFeeds } from "$lib/state/savedFeeds.svelte";
  import { savedLists } from "$lib/state/savedLists.svelte";
  import { layout } from "$lib/state/layout.svelte";
  import { nav } from "$lib/state/navigation.svelte";
  import { settingsState } from "$lib/state/settings.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/domain/scrollMemory";
  import { isRendered } from "$lib/domain/visibility";
  import {
    applyPendingColumn,
    loadColumnTimeline,
    refreshColumnTimeline,
    timelineForColumn,
  } from "$lib/state/timeline.svelte";

  let {
    column,
    index,
    preview = false,
  }: { column: DeckFeedColumn; index: number; preview?: boolean } = $props();

  const columnStatus = $derived(
    preview ? "idle" : (timelineForColumn(column.id)?.status ?? "idle"),
  );
  const columnErrorDetail = $derived(
    preview ? "" : (timelineForColumn(column.id)?.error?.detail ?? ""),
  );

  $effect(() => {
    const status = auth.status;
    if (preview || status !== "ready") return;
    if (timelineForColumn(column.id)?.status === "idle") {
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
      case "videos":
        return t("deck.videos");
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

  function isMediaColumn(column: DeckFeedColumn): boolean {
    return column.kind === "media" || column.kind === "author-media";
  }

  function postsFor(column: DeckFeedColumn): TimelinePost[] {
    const posts = timelineForColumn(column.id).posts;
    const bookmarked =
      column.kind === "bookmarks"
        ? posts.filter((post) => actionFor(post).bookmarked)
        : posts;
    const viewerDid = auth.account?.did ?? null;
    const filtered = filterColumnPosts(bookmarked, column.settings, viewerDid);
    const visible =
      column.kind === "replies" || column.kind === "author-replies"
        ? filtered
        : filterUnfollowedReplies(
            filtered,
            viewerDid,
            settingsState.display?.feedView.hideRepliesByUnfollowed ?? true,
          );
    return filterModeratedPosts(
      visible,
      moderationUi.mutes,
      moderationUi.blocks,
    );
  }

  const posts = $derived(postsFor(column));
  const pendingCount = $derived(
    preview ? 0 : (timelineForColumn(column.id)?.pending.length ?? 0),
  );
  const width = $derived(columnWidth(column));
  const scrollKey = $derived(
    accountScrollKey(auth.account?.did, `column:${column.id}`),
  );
  let scroller = $state<HTMLDivElement | null>(null);

  $effect(() => {
    const pending = preview
      ? 0
      : (timelineForColumn(column.id)?.pending.length ?? 0);
    const target = scroller;
    if (preview || pending === 0 || !target || target.scrollTop > 8) return;
    untrack(() => {
      applyPendingColumn(column.id);
      target.scrollTop = 0;
    });
  });

  $effect(() => {
    const seconds = column.settings?.autoScrollSeconds ?? 0;
    const target = scroller;
    if (preview || seconds <= 0 || !target) return;
    const timer = window.setInterval(() => {
      if (!scroller || !isRendered(scroller)) return;
      const atBottom =
        scroller.scrollTop + scroller.clientHeight >=
        scroller.scrollHeight - 4;
      scroller.scrollTo({
        top: atBottom
          ? 0
          : scroller.scrollTop + scroller.clientHeight * 0.85,
        behavior: "smooth",
      });
    }, seconds * 1000);
    return () => window.clearInterval(timer);
  });

  async function revealPending() {
    if (preview) return;
    applyPendingColumn(column.id);
    await tick();
    scroller?.scrollTo({ top: 0, behavior: "smooth" });
  }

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
    refreshing={!preview && columnStatus === "loading"}
  />

  <div
    bind:this={scroller}
    {@attach scrollMemory(scrollKey)}
    class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto"
  >
    {#if !preview && pendingCount > 0}
      <div class="pointer-events-none sticky top-2 z-10 flex h-0 justify-center">
        <button
          type="button"
          onclick={revealPending}
          class="pointer-events-auto inline-flex h-8 items-center gap-1.5 rounded-lg border border-line bg-panel px-3 text-xs font-medium text-ink transition-colors hover:bg-panel-2"
        >
          <ArrowUp aria-hidden="true" />
          {t("timeline.newPosts", { count: pendingCount })}
        </button>
      </div>
    {/if}
    {#if !preview && columnStatus === "idle"}
      <TimelineState loading message={t("timeline.loading")} />
    {:else if !preview && columnStatus === "loading"}
      <TimelineState loading message={t("timeline.loading")} />
    {:else if !preview && columnStatus === "error"}
      <TimelineState
        message={t("timeline.error", {
          detail: columnErrorDetail,
        })}
        onRetry={() => void loadColumnTimeline(column.id)}
      />
    {:else if posts.length === 0}
      <p class="px-4 py-8 text-sm text-ink-faint">{t("deck.empty")}</p>
    {:else}
      {#if isMediaColumn(column)}
        <MediaGallery
          posts={posts}
          columns={column.settings?.mediaColumns ?? 3}
        />
      {:else}
        <div>
          {#each posts as post, index (post.id)}
            <LazyPostCard
              {post}
              compact
              eager={index < 6}
              active={nav.view.kind === "home" && layout.mode === "deck"}
            />
          {/each}
        </div>
      {/if}
      {#if !preview}
        <TimelineLoadMore columnId={column.id} compact />
      {/if}
    {/if}
  </div>
</div>
