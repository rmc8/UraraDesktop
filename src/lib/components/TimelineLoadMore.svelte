<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Button } from "$lib/components/ui/button";
  import { t } from "$lib/i18n.svelte";
  import {
    loadMoreTimeline,
    timelineFor,
    type FeedKind,
  } from "$lib/timeline.svelte";

  let { feed, compact = false }: { feed: FeedKind; compact?: boolean } =
    $props();

  const state = $derived(timelineFor(feed));
</script>

{#if state.loadingMore || state.loadMoreError || state.cursor}
  <div
    class={compact
      ? "flex flex-col items-center gap-2 px-4 py-4"
      : "flex flex-col items-center gap-2 px-6 py-4"}
  >
    {#if state.loadingMore}
      <span class="flex items-center gap-2 text-xs text-ink-faint">
        <LoaderCircle class="animate-spin" />
        {t("timeline.loadingMore")}
      </span>
    {:else if state.loadMoreError}
      <p class="text-xs text-ink-faint">
        {t("timeline.error", { detail: state.loadMoreError.detail ?? "" })}
      </p>
      <Button
        variant="outline"
        size="sm"
        class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
        onclick={() => void loadMoreTimeline(feed)}
      >
        {t("timeline.retry")}
      </Button>
    {:else if state.cursor}
      <Button
        variant="outline"
        size="sm"
        class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
        onclick={() => void loadMoreTimeline(feed)}
      >
        {t("timeline.loadMore")}
      </Button>
    {/if}
  </div>
{/if}
