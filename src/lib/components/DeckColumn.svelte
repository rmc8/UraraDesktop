<script lang="ts">
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import MoreHorizontal from "@lucide/svelte/icons/more-horizontal";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import PostCard from "./PostCard.svelte";
  import TimelineLoadMore from "./TimelineLoadMore.svelte";
  import TimelineState from "./TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
  import {
    deck,
    moveColumn,
    removeColumn,
    type DeckFeedColumn,
  } from "$lib/deck.svelte";
  import { getDemoPosts } from "$lib/demo";
  import { t } from "$lib/i18n.svelte";
  import type { TimelinePost } from "$lib/post";
  import { actionFor } from "$lib/postActions.svelte";
  import { savedFeeds } from "$lib/savedFeeds.svelte";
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

  const title = $derived.by(() => {
    switch (column.kind) {
      case "following":
        return t("tabs.following");
      case "discover":
        return t("tabs.discover");
      case "bookmarks":
        return t("nav.bookmarks");
      case "feed": {
        const savedTitle =
          column.title?.trim() ||
          savedFeeds.items
            .find((feed) => feed.uri === column.target)
            ?.title.trim();
        return savedTitle || t("deck.customFeed");
      }
    }
  });

  function postsFor(column: DeckFeedColumn): TimelinePost[] {
    if (!preview) {
      const posts = timelineForColumn(column.id).posts;
      return column.kind === "bookmarks"
        ? posts.filter((post) => actionFor(post).bookmarked)
        : posts;
    }
    const demo = getDemoPosts();
    if (column.kind === "bookmarks") {
      return demo.filter((post) => actionFor(post).bookmarked);
    }
    return demo;
  }

  const posts = $derived(postsFor(column));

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
  class="flex w-[340px] min-w-[340px] shrink-0 flex-col border-r border-line last:border-r-0"
>
  <header
    class="flex h-11 shrink-0 items-center gap-1 border-b border-line bg-canvas pl-4 pr-2"
  >
    <h2 class="min-w-0 flex-1 truncate text-sm font-medium">{title}</h2>
    <span class="font-mono text-xs tabular-nums text-ink-faint">
      {posts.length}
    </span>
    <DropdownMenu.Root>
      <DropdownMenu.Trigger>
        {#snippet child({ props })}
          <Button
            {...props}
            variant="ghost"
            size="icon-sm"
            aria-label={t("deck.columnMenu")}
            title={t("deck.columnMenu")}
            class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
          >
            <MoreHorizontal />
          </Button>
        {/snippet}
      </DropdownMenu.Trigger>
      <DropdownMenu.Content align="end" class="w-44">
        <DropdownMenu.Item disabled={preview} onSelect={refresh}>
          <RefreshCw data-icon="inline-start" />
          {t("common.refresh")}
        </DropdownMenu.Item>
        <DropdownMenu.Item
          disabled={index === 0}
          onSelect={() => moveColumn(column.id, -1)}
        >
          <ChevronLeft data-icon="inline-start" />
          {t("deck.moveLeft")}
        </DropdownMenu.Item>
        <DropdownMenu.Item
          disabled={index === deck.columns.length - 1}
          onSelect={() => moveColumn(column.id, 1)}
        >
          <ChevronRight data-icon="inline-start" />
          {t("deck.moveRight")}
        </DropdownMenu.Item>
        <DropdownMenu.Separator />
        <DropdownMenu.Item
          variant="destructive"
          onSelect={() => removeColumn(column.id)}
        >
          <Trash2 data-icon="inline-start" />
          {t("deck.remove")}
        </DropdownMenu.Item>
      </DropdownMenu.Content>
    </DropdownMenu.Root>
  </header>

  <div class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto">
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
