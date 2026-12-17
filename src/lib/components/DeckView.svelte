<script lang="ts">
  import Composer from "./Composer.svelte";
  import PostCard from "./PostCard.svelte";
  import TimelineLoadMore from "./TimelineLoadMore.svelte";
  import TimelineState from "./TimelineState.svelte";
  import { t } from "$lib/i18n.svelte";
  import type { TimelinePost } from "$lib/post";
  import {
    loadTimeline,
    timelineFor,
    type FeedKind,
  } from "$lib/timeline.svelte";

  let {
    followingPosts,
    discoverPosts,
    bookmarks,
    preview = false,
  }: {
    followingPosts: TimelinePost[];
    discoverPosts: TimelinePost[];
    bookmarks: TimelinePost[];
    preview?: boolean;
  } = $props();

  interface DeckColumn {
    id: string;
    title: string;
    posts: TimelinePost[];
    composer?: boolean;
    feed?: FeedKind;
  }

  const columns = $derived<DeckColumn[]>([
    {
      id: "following",
      title: t("tabs.following"),
      posts: followingPosts,
      composer: true,
      feed: "following",
    },
    {
      id: "discover",
      title: t("tabs.discover"),
      posts: discoverPosts,
      feed: "discover",
    },
    {
      id: "bookmarks",
      title: t("nav.bookmarks"),
      posts: bookmarks,
    },
  ]);
</script>

<section class="flex min-w-0 flex-1 overflow-x-auto">
  {#each columns as column (column.id)}
    {@const feed = column.feed}
    {@const state = feed ? timelineFor(feed) : null}
    <div
      class="flex min-w-[300px] flex-1 flex-col border-r border-line last:border-r-0"
    >
      <header
        class="flex h-11 shrink-0 items-center justify-between border-b border-line bg-canvas px-4"
      >
        <h2 class="text-sm font-medium">{column.title}</h2>
        <span class="font-mono text-xs tabular-nums text-ink-faint">
          {column.posts.length}
        </span>
      </header>
      <div class="flex-1 overflow-y-auto">
        {#if column.composer}
          <div class="border-b border-line px-4 py-4">
            <Composer />
          </div>
        {/if}
        {#if state && feed && !preview && state.status === "loading"}
          <TimelineState loading message={t("timeline.loading")} />
        {:else if state && feed && !preview && state.status === "error"}
          <TimelineState
            message={t("timeline.error", {
              detail: state.error?.detail ?? "",
            })}
            onRetry={() => void loadTimeline(feed)}
          />
        {:else if column.posts.length === 0}
          <p class="px-4 py-8 text-sm text-ink-faint">{t("deck.empty")}</p>
        {:else}
          <div>
            {#each column.posts as post (post.id)}
              <PostCard {post} compact />
            {/each}
          </div>
          {#if feed}
            <TimelineLoadMore {feed} compact />
          {/if}
        {/if}
      </div>
    </div>
  {/each}
</section>
