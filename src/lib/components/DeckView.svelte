<script lang="ts">
  import Composer from "./Composer.svelte";
  import PostCard from "./PostCard.svelte";
  import TimelineLoadMore from "./TimelineLoadMore.svelte";
  import { t } from "$lib/i18n.svelte";
  import type { TimelinePost } from "$lib/post";

  let { posts }: { posts: TimelinePost[] } = $props();

  const columns = $derived([
    { id: "home", title: t("nav.home"), posts, composer: true },
    {
      id: "discover",
      title: t("tabs.discover"),
      posts: [...posts].sort((a, b) => b.stats.likes - a.stats.likes),
      composer: false,
    },
    {
      id: "bookmarks",
      title: t("nav.bookmarks"),
      posts: posts.filter((post) => post.bookmarked),
      composer: false,
    },
  ]);
</script>

<section class="flex min-w-0 flex-1 overflow-x-auto">
  {#each columns as column (column.id)}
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
        {#if column.posts.length === 0}
          <p class="px-4 py-8 text-sm text-ink-faint">{t("deck.empty")}</p>
        {:else}
          <div>
            {#each column.posts as post (post.id)}
              <PostCard {post} compact />
            {/each}
          </div>
          {#if column.composer}
            <TimelineLoadMore compact />
          {/if}
        {/if}
      </div>
    </div>
  {/each}
</section>
