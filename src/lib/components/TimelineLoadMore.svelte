<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Button } from "$lib/components/ui/button";
  import { t } from "$lib/i18n.svelte";
  import {
    loadMoreColumnTimeline,
    loadMoreTimeline,
    timelineFor,
    timelineForColumn,
    type FeedKind,
  } from "$lib/timeline.svelte";

  let {
    feed,
    columnId,
    compact = false,
  }: { feed?: FeedKind; columnId?: string; compact?: boolean } = $props();

  const feedState = $derived(
    columnId !== undefined ? timelineForColumn(columnId) : timelineFor(feed!),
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
      feedState.status !== "ready" ||
      !feedState.cursor ||
      feedState.loadingMore ||
      feedState.loadMoreError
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

{#if feedState.loadingMore || feedState.loadMoreError || feedState.cursor}
  <div
    class={compact
      ? "flex flex-col items-center gap-2 px-4 py-4"
      : "flex flex-col items-center gap-2 px-6 py-4"}
  >
    <div bind:this={sentinel} class="h-px w-full" aria-hidden="true"></div>
    {#if feedState.loadingMore}
      <span class="flex items-center gap-2 text-xs text-ink-faint">
        <LoaderCircle class="animate-spin" />
        {t("timeline.loadingMore")}
      </span>
    {:else if feedState.loadMoreError}
      <p class="text-xs text-ink-faint">
        {t("timeline.error", { detail: feedState.loadMoreError.detail ?? "" })}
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
