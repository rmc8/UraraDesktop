<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Button } from "$lib/components/ui/button";
  import { t } from "$lib/i18n.svelte";
  import { loadMoreTimeline, timeline } from "$lib/timeline.svelte";

  let { compact = false }: { compact?: boolean } = $props();
</script>

{#if timeline.loadingMore || timeline.loadMoreError || timeline.cursor}
  <div
    class={compact
      ? "flex flex-col items-center gap-2 px-4 py-4"
      : "flex flex-col items-center gap-2 px-6 py-4"}
  >
    {#if timeline.loadingMore}
      <span class="flex items-center gap-2 text-xs text-ink-faint">
        <LoaderCircle class="animate-spin" />
        {t("timeline.loadingMore")}
      </span>
    {:else if timeline.loadMoreError}
      <p class="text-xs text-ink-faint">
        {t("timeline.error", { detail: timeline.loadMoreError.detail ?? "" })}
      </p>
      <Button
        variant="outline"
        size="sm"
        class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
        onclick={() => void loadMoreTimeline()}
      >
        {t("timeline.retry")}
      </Button>
    {:else if timeline.cursor}
      <Button
        variant="outline"
        size="sm"
        class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
        onclick={() => void loadMoreTimeline()}
      >
        {t("timeline.loadMore")}
      </Button>
    {/if}
  </div>
{/if}
