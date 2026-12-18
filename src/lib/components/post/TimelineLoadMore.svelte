<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Button } from "$lib/components/ui/button";
  import { t } from "$lib/state/i18n.svelte";
  import { type FeedKind } from "$lib/domain/timelineFeed";
import { loadMoreColumnTimeline, loadMoreTimeline, timelineFor, timelineForColumn } from "$lib/state/timeline.svelte";

  let {
    feed,
    columnId,
    compact = false,
  }: { feed?: FeedKind; columnId?: string; compact?: boolean } = $props();

  const status = $derived(
    columnId !== undefined
      ? (timelineForColumn(columnId)?.status ?? "idle")
      : timelineFor(feed!)?.status,
  );
  const cursor = $derived(
    columnId !== undefined
      ? (timelineForColumn(columnId)?.cursor ?? null)
      : (timelineFor(feed!)?.cursor ?? null),
  );
  const loadingMore = $derived(
    columnId !== undefined
      ? Boolean(timelineForColumn(columnId)?.loadingMore)
      : Boolean(timelineFor(feed!)?.loadingMore),
  );
  const loadMoreErrorDetail = $derived(
    columnId !== undefined
      ? (timelineForColumn(columnId)?.loadMoreError?.detail ?? "")
      : (timelineFor(feed!)?.loadMoreError?.detail ?? ""),
  );
  const showLoadMoreError = $derived(
    columnId !== undefined
      ? Boolean(timelineForColumn(columnId)?.loadMoreError)
      : Boolean(timelineFor(feed!)?.loadMoreError),
  );
  let sentinel = $state<HTMLDivElement | null>(null);

  function loadMore() {
    if (columnId !== undefined) {
      void loadMoreColumnTimeline(columnId);
    } else if (feed) {
      void loadMoreTimeline(feed);
    }
  }

  $effect(() => {
    const target = sentinel;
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
        if (entries.some((entry) => entry.isIntersecting)) {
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
        <LoaderCircle class="animate-spin" />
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
