<script lang="ts">
  import { tick, untrack } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import ArrowUp from "@lucide/svelte/icons/arrow-up";
  import LazyPostCard from "../post/LazyPostCard.svelte";
  import TimelineLoadMore from "../post/TimelineLoadMore.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/domain/scrollMemory";
  import { filterModeratedPosts } from "$lib/domain/postFilter";
  import { feedIdentity, type TimelineFeed } from "$lib/domain/timelineFeed";
  import { moderationUi } from "$lib/state/moderation.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { goBack } from "$lib/state/navigation.svelte";
  import {
    applyPendingSingleFeed,
    loadSingleFeed,
    timelineForSingle,
  } from "$lib/state/timeline.svelte";

  let { feed, title }: { feed: TimelineFeed; title: string } = $props();

  const feedState = $derived(timelineForSingle(feed));
  const posts = $derived(
    filterModeratedPosts(
      feedState.posts,
      moderationUi.mutes,
      moderationUi.blocks,
    ),
  );
  const pendingCount = $derived(feedState.pending.length);
  const scrollKey = $derived(
    accountScrollKey(
      auth.account?.did,
      `single:${feedIdentity(feed)}`,
    ),
  );
  let scroller = $state<HTMLDivElement | null>(null);

  $effect(() => {
    if (!isTauriRuntime() || auth.status !== "ready" || !auth.account) return;
    const current = feed;
    if (timelineForSingle(current).status === "idle") {
      untrack(() => void loadSingleFeed(current));
    }
  });

  $effect(() => {
    const pending = pendingCount;
    const target = scroller;
    const current = feed;
    if (pending === 0 || !target || target.scrollTop > 8) return;
    untrack(() => {
      applyPendingSingleFeed(current);
      target.scrollTop = 0;
    });
  });

  async function revealPending() {
    applyPendingSingleFeed(feed);
    await tick();
    scroller?.scrollTo({ top: 0, behavior: "smooth" });
  }
</script>

<main class="flex min-w-0 flex-1">
  <section class="flex min-w-0 flex-1 flex-col border-r border-line">
    <header class="shrink-0 border-b border-line bg-canvas">
      <div class="mx-auto flex h-11 w-full max-w-content items-center gap-1 px-6">
        <button
          type="button"
          aria-label={t("feed.back")}
          title={t("feed.back")}
          onclick={goBack}
          class="grid size-8 shrink-0 place-items-center rounded-lg text-ink-muted transition-colors hover:bg-panel-2 hover:text-ink"
        >
          <ArrowLeft />
        </button>
        <h1 class="min-w-0 flex-1 truncate text-base font-medium">
          {title || t("deck.customFeed")}
        </h1>
      </div>
    </header>

    <div
      bind:this={scroller}
      {@attach scrollMemory(scrollKey)}
      class="flex-1 overflow-y-auto"
    >
      {#if pendingCount > 0}
        <div
          class="pointer-events-none sticky top-2 z-10 flex h-0 justify-center"
        >
          <button
            type="button"
            onclick={revealPending}
            class="pointer-events-auto inline-flex h-8 items-center gap-1.5 rounded-lg border border-line bg-panel px-3 text-xs font-medium text-ink transition-colors hover:bg-panel-2"
          >
            <ArrowUp class="size-3.5" aria-hidden="true" />
            {t("timeline.newPosts", { count: pendingCount })}
          </button>
        </div>
      {/if}

      <div class="mx-auto w-full max-w-content">
        {#if !isTauriRuntime() ||
          (auth.status !== "ready" && !isAuthInProgress())}
          <TimelineState message={t("timeline.signedOut")} />
        {:else if auth.status !== "ready"}
          <TimelineState loading message={t("timeline.loading")} />
        {:else if feedState.status === "loading" && posts.length === 0}
          <TimelineState loading message={t("timeline.loading")} />
        {:else if feedState.status === "error"}
          <TimelineState
            message={t("timeline.error", {
              detail: feedState.error?.detail ?? "",
            })}
            onRetry={() => void loadSingleFeed(feed)}
          />
        {:else if posts.length === 0}
          <TimelineState message={t("timeline.empty")} />
        {:else}
          <div>
            {#each posts as post, index (post.id)}
              <LazyPostCard {post} eager={index < 8} />
            {/each}
          </div>
          <TimelineLoadMore singleFeed={feed} />
        {/if}
      </div>
    </div>
  </section>
</main>
