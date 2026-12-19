<script lang="ts">
  import { Spinner } from "$lib/components/ui/spinner";
  import { Button } from "$lib/components/ui/button";
  import { t } from "$lib/state/i18n.svelte";
  import { isRendered } from "$lib/domain/visibility";
  import { layout } from "$lib/state/layout.svelte";
  import { nav } from "$lib/state/navigation.svelte";
  import { type FeedKind, type TimelineFeed } from "$lib/domain/timelineFeed";
import { loadMoreColumnTimeline, loadMoreSingleFeed, loadMoreTimeline, timelineFor, timelineForColumn, timelineForSingle } from "$lib/state/timeline.svelte";

  let {
    feed,
    columnId,
    singleFeed,
    compact = false,
  }: {
    feed?: FeedKind;
    columnId?: string;
    singleFeed?: TimelineFeed;
    compact?: boolean;
  } = $props();

  const feedState = $derived(
    columnId !== undefined
      ? timelineForColumn(columnId)
      : singleFeed
        ? timelineForSingle(singleFeed)
        : timelineFor(feed!),
  );
  const status = $derived(feedState?.status ?? "idle");
  const cursor = $derived(feedState?.cursor ?? null);
  const loadingMore = $derived(Boolean(feedState?.loadingMore));
  const loadMoreErrorDetail = $derived(feedState?.loadMoreError?.detail ?? "");
  const showLoadMoreError = $derived(Boolean(feedState?.loadMoreError));
  let sentinel = $state<HTMLDivElement | null>(null);

  function loadMore() {
    if (columnId !== undefined) {
      void loadMoreColumnTimeline(columnId);
    } else if (singleFeed) {
      void loadMoreSingleFeed(singleFeed);
    } else if (feed) {
      void loadMoreTimeline(feed);
    }
  }

  $effect(() => {
    const target = sentinel;
    // Reconnect when the retained home layout becomes visible again.
    void layout.mode;
    void nav.view.kind;
    if (
      !target ||
      status !== "ready" ||
      !cursor ||
      loadingMore ||
      showLoadMoreError
    ) {
      return;
    }

    const observer = new IntersectionObserver(
      (entries) => {
        if (
          entries.some((entry) => entry.isIntersecting) &&
          isRendered(target)
        ) {
          loadMore();
        }
      },
      { rootMargin: "400px 0px" },
    );
    observer.observe(target);
    return () => observer.disconnect();
  });
</script>

{#if loadingMore || showLoadMoreError || cursor}
  <div
    class={compact
      ? "flex flex-col items-center gap-2 px-4 py-4"
      : "flex flex-col items-center gap-2 px-6 py-4"}
  >
    <div bind:this={sentinel} class="h-px w-full" aria-hidden="true"></div>
    {#if loadingMore}
      <span class="flex items-center gap-2 text-xs text-ink-faint">
        <Spinner class="animate-spin" />
        {t("timeline.loadingMore")}
      </span>
    {:else if showLoadMoreError}
      <p class="text-xs text-ink-faint">
        {t("timeline.error", { detail: loadMoreErrorDetail })}
      </p>
      <Button
        variant="outline"
        size="sm"
        class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
        onclick={loadMore}
      >
        {t("timeline.retry")}
      </Button>
    {/if}
  </div>
{/if}
