<script lang="ts">
  import type { Component } from "svelte";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import Globe from "@lucide/svelte/icons/globe";
  import House from "@lucide/svelte/icons/house";
  import Layers from "@lucide/svelte/icons/layers";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import MoreHorizontal from "@lucide/svelte/icons/more-horizontal";
  import Plus from "@lucide/svelte/icons/plus";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import PostCard from "./PostCard.svelte";
  import TimelineLoadMore from "./TimelineLoadMore.svelte";
  import TimelineState from "./TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
  import {
    addColumn,
    deck,
    hasColumnKind,
    hasFeedColumn,
    moveColumn,
    removeColumn,
    type DeckColumn,
    type DeckColumnKind,
  } from "$lib/deck.svelte";
  import { getDemoPosts } from "$lib/demo";
  import { t } from "$lib/i18n.svelte";
  import type { TimelinePost } from "$lib/post";
  import {
    loadSavedFeeds,
    savedFeeds,
    type SavedFeedSummary,
  } from "$lib/savedFeeds.svelte";
  import {
    loadColumnTimeline,
    refreshColumnTimeline,
    timelineForColumn,
  } from "$lib/timeline.svelte";

  let { preview = false }: { preview?: boolean } = $props();

  let pickerOpen = $state(false);

  const builtInKinds: {
    kind: Exclude<DeckColumnKind, "feed">;
    labelKey: string;
    icon: Component;
  }[] = [
    { kind: "following", labelKey: "tabs.following", icon: House },
    { kind: "discover", labelKey: "tabs.discover", icon: Globe },
    { kind: "bookmarks", labelKey: "nav.bookmarks", icon: Bookmark },
  ];

  const availableBuiltIns = $derived(
    builtInKinds.filter((item) => !hasColumnKind(item.kind)),
  );
  const availableFeeds = $derived(
    savedFeeds.items.filter((feed) => !hasFeedColumn(feed.uri)),
  );

  $effect(() => {
    if (pickerOpen && !preview) void loadSavedFeeds();
  });

  function titleFor(column: DeckColumn): string {
    switch (column.kind) {
      case "following":
        return t("tabs.following");
      case "discover":
        return t("tabs.discover");
      case "bookmarks":
        return t("nav.bookmarks");
      case "feed": {
        const title =
          column.title?.trim() ||
          savedFeeds.items
            .find((feed) => feed.uri === column.target)
            ?.title.trim();
        return title || t("deck.customFeed");
      }
    }
  }

  function postsForColumn(column: DeckColumn): TimelinePost[] {
    if (!preview) return timelineForColumn(column.id).posts;
    const demo = getDemoPosts();
    if (column.kind === "bookmarks") {
      return demo.filter((post) => post.bookmarked);
    }
    return demo;
  }

  function refreshColumn(id: string) {
    if (preview) return;
    if (timelineForColumn(id).status === "ready") {
      void refreshColumnTimeline(id);
    } else {
      void loadColumnTimeline(id);
    }
  }

  function addBuiltIn(kind: Exclude<DeckColumnKind, "feed">) {
    addColumn(kind);
    pickerOpen = false;
  }

  function addFeed(feed: SavedFeedSummary) {
    addColumn("feed", feed.uri, feed.title);
    pickerOpen = false;
  }
</script>

<section class="flex min-w-0 flex-1 overflow-x-auto">
  {#each deck.columns as column, index (column.id)}
    {@const state = preview ? null : timelineForColumn(column.id)}
    {@const posts = postsForColumn(column)}
    <div
      class="flex w-[340px] min-w-[340px] shrink-0 flex-col border-r border-line last:border-r-0"
    >
      <header
        class="flex h-11 shrink-0 items-center gap-1 border-b border-line bg-canvas pl-4 pr-2"
      >
        <h2 class="min-w-0 flex-1 truncate text-sm font-medium">
          {titleFor(column)}
        </h2>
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
            <DropdownMenu.Item
              disabled={preview}
              onSelect={() => refreshColumn(column.id)}
            >
              <RefreshCw data-icon="inline-start" />
              {t("deck.refresh")}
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

      <div class="flex-1 overflow-y-auto">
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
  {/each}

  <div
    class="flex w-[340px] min-w-[340px] shrink-0 flex-col border-r border-line last:border-r-0"
  >
    <header
      class="flex h-11 shrink-0 items-center border-b border-line bg-canvas px-4"
    >
      <h2 class="text-sm font-medium text-ink-muted">{t("deck.addColumn")}</h2>
    </header>
    <div class="p-4">
      <Button
        variant="outline"
        onclick={() => (pickerOpen = true)}
        class="h-10 w-full justify-center gap-2 rounded-xl border-dashed border-line bg-transparent text-sm font-normal text-ink-muted hover:bg-panel-2 hover:text-ink"
      >
        <Plus data-icon="inline-start" />
        {t("deck.addColumn")}
      </Button>
    </div>
  </div>
</section>

<Dialog.Root bind:open={pickerOpen}>
  <Dialog.Content class="sm:max-w-sm">
    <Dialog.Header>
      <Dialog.Title>{t("deck.pickTitle")}</Dialog.Title>
      <Dialog.Description>{t("deck.pickDescription")}</Dialog.Description>
    </Dialog.Header>
    <div class="flex flex-col gap-4">
      {#if availableBuiltIns.length > 0}
        <div class="flex flex-col gap-1">
          {#each availableBuiltIns as item (item.kind)}
            {@const Icon = item.icon}
            <Button
              variant="ghost"
              onclick={() => addBuiltIn(item.kind)}
              class="h-9 w-full justify-start gap-2.5 rounded-lg px-2.5 text-sm font-normal text-ink hover:bg-panel-2"
            >
              <Icon data-icon="inline-start" />
              {t(item.labelKey)}
            </Button>
          {/each}
        </div>
      {/if}

      <div class="flex flex-col gap-1">
        <span class="px-2.5 text-xs text-ink-faint">
          {t("deck.customFeeds")}
        </span>
        {#if savedFeeds.loading && !savedFeeds.loaded}
          <span class="flex items-center gap-2 px-2.5 py-2 text-sm text-ink-faint">
            <LoaderCircle class="animate-spin" />
            {t("deck.loadingFeeds")}
          </span>
        {:else if savedFeeds.error}
          <div class="flex items-center justify-between gap-2 px-2.5 py-1">
            <span class="text-xs leading-relaxed text-ink-faint">
              {t("deck.feedsError")}
            </span>
            <Button
              variant="ghost"
              size="sm"
              class="h-7 rounded-lg px-2 text-xs text-ink-muted hover:text-ink"
              onclick={() => void loadSavedFeeds(true)}
            >
              {t("timeline.retry")}
            </Button>
          </div>
        {:else if availableFeeds.length === 0}
          <p class="px-2.5 py-2 text-sm text-ink-faint">
            {t("deck.noSavedFeeds")}
          </p>
        {:else}
          <div class="flex max-h-60 flex-col gap-1 overflow-y-auto">
            {#each availableFeeds as feed (feed.uri)}
              <Button
                variant="ghost"
                onclick={() => addFeed(feed)}
                class="h-9 w-full justify-start gap-2.5 rounded-lg px-2.5 text-sm font-normal text-ink hover:bg-panel-2"
              >
                <Layers data-icon="inline-start" />
                <span class="truncate">{feed.title}</span>
              </Button>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  </Dialog.Content>
</Dialog.Root>
