<script lang="ts">
  import { untrack } from "svelte";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import BookmarkPlus from "@lucide/svelte/icons/bookmark-plus";
  import Compass from "@lucide/svelte/icons/compass";
  import History from "@lucide/svelte/icons/history";
  import { Spinner } from "$lib/components/ui/spinner";
  import X from "@lucide/svelte/icons/x";
  import { Button } from "$lib/components/ui/button";
  import { t } from "$lib/state/i18n.svelte";
  import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
  import {
    clearSearchHistory,
    isSavedSearch,
    removeSavedSearch,
    removeSearchHistory,
    saveSearchQuery,
    searchHistory,
  } from "$lib/state/search.svelte";
  import { exploreState, loadExploreFeeds } from "$lib/state/explore.svelte";
  import { openFeedView, navigate } from "$lib/state/navigation.svelte";

  let {
    compact = false,
    showExplore = false,
    currentQuery = "",
    onSelect,
  }: {
    compact?: boolean;
    showExplore?: boolean;
    currentQuery?: string;
    onSelect: (query: string) => void;
  } = $props();

  const saveCandidate = $derived(currentQuery.trim());
  const canSave = $derived(
    Boolean(saveCandidate) && !isSavedSearch(saveCandidate),
  );

  $effect(() => {
    if (!showExplore) return;
    const ready = isTauriRuntime() && auth.status === "ready";
    if (!ready) return;
    untrack(() => void loadExploreFeeds());
  });

  function saveCurrent() {
    saveSearchQuery(saveCandidate);
  }
</script>

<div class={compact ? "flex flex-col gap-4 px-4 py-4" : "flex flex-col gap-6 px-6 py-6"}>
  {#if searchHistory.queries.length > 0}
    <section class="flex flex-col gap-1">
      <div class="flex items-center justify-between px-2">
        <h2 class="text-xs font-medium text-ink-muted">
          {t("search.recent")}
        </h2>
        <Button
          type="button"
          variant="ghost"
          size="sm"
          onclick={clearSearchHistory}
          class="text-ink-faint hover:text-ink"
        >
          {t("search.clearHistory")}
        </Button>
      </div>
      <ul class="flex flex-col">
        {#each searchHistory.queries as query (query)}
          <li class="flex items-center gap-1">
            <button
              type="button"
              onclick={() => onSelect(query)}
              class="flex h-9 min-w-0 flex-1 items-center gap-2.5 rounded-lg px-2 text-left text-sm text-ink transition-colors hover:bg-panel-2"
            >
              <History class="size-4 shrink-0 text-ink-faint" />
              <span class="truncate">{query}</span>
            </button>
            <Button
              type="button"
              variant="ghost"
              size="icon-sm"
              aria-label={t("search.removeHistory")}
              title={t("search.removeHistory")}
              onclick={() => removeSearchHistory(query)}
              class="text-ink-faint hover:text-ink"
            >
              <X />
            </Button>
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  {#if searchHistory.saved.length > 0 || canSave}
    <section class="flex flex-col gap-1">
      <div class="flex items-center justify-between px-2">
        <h2 class="text-xs font-medium text-ink-muted">
          {t("search.saved")}
        </h2>
        {#if canSave}
          <Button
            type="button"
            variant="ghost"
            size="sm"
            onclick={saveCurrent}
            class="text-ink-faint hover:text-ink"
          >
            <BookmarkPlus data-icon="inline-start" />
            {t("search.save")}
          </Button>
        {/if}
      </div>
      {#if searchHistory.saved.length > 0}
        <ul class="flex flex-col">
          {#each searchHistory.saved as query (query)}
            <li class="flex items-center gap-1">
              <button
                type="button"
                onclick={() => onSelect(query)}
                class="flex h-9 min-w-0 flex-1 items-center gap-2.5 rounded-lg px-2 text-left text-sm text-ink transition-colors hover:bg-panel-2"
              >
                <Bookmark class="size-4 shrink-0 text-ink-faint" />
                <span class="truncate">{query}</span>
              </button>
              <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                aria-label={t("search.removeSaved")}
                title={t("search.removeSaved")}
                onclick={() => removeSavedSearch(query)}
                class="text-ink-faint hover:text-ink"
              >
                <X />
              </Button>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}

  {#if showExplore}
    <section class="flex flex-col gap-2">
      <div class="flex items-center justify-between px-2">
        <h2 class="text-xs font-medium text-ink-muted">
          {t("search.explore")}
        </h2>
        <Button
          type="button"
          variant="ghost"
          size="sm"
          onclick={() => navigate({ kind: "explore" })}
          class="text-ink-faint hover:text-ink"
        >
          {t("search.allFeeds")}
        </Button>
      </div>
      {#if exploreState.status === "loading" && exploreState.feeds.length === 0}
        <p class="flex items-center gap-2 px-2 text-xs text-ink-faint">
          <Spinner class="size-3.5 animate-spin" />
          {t("search.loading")}
        </p>
      {:else if exploreState.status === "error"}
        <div class="flex flex-col gap-2 px-2">
          <p class="text-xs text-ink-faint">
            {t("search.exploreError", {
              detail: exploreState.error?.detail ?? "",
            })}
          </p>
          <Button
            type="button"
            variant="outline"
            size="sm"
            onclick={() => void loadExploreFeeds(true)}
            class="self-start"
          >
            {t("timeline.retry")}
          </Button>
        </div>
      {:else if exploreState.status === "ready" && exploreState.feeds.length === 0}
        <p class="px-2 text-xs text-ink-faint">{t("search.exploreEmpty")}</p>
      {:else if exploreState.feeds.length > 0}
        <ul class="flex flex-col">
          {#each exploreState.feeds as feed (feed.uri)}
            <li>
              <button
                type="button"
                onclick={() =>
                  openFeedView({ kind: "feed", uri: feed.uri }, feed.title)}
                class="flex w-full items-start gap-3 rounded-lg px-2 py-2 text-left transition-colors hover:bg-panel-2"
              >
                {#if feed.avatar}
                  <img
                    src={feed.avatar}
                    alt=""
                    loading="lazy"
                    class="size-9 shrink-0 rounded-lg bg-panel-2 object-cover"
                  />
                {:else}
                  <span
                    class="grid size-9 shrink-0 place-items-center rounded-lg bg-panel-2 text-ink-faint"
                  >
                    <Compass class="size-4" />
                  </span>
                {/if}
                <span class="min-w-0 flex-1">
                  <span class="block truncate text-sm font-medium text-ink">
                    {feed.title}
                  </span>
                  {#if feed.creatorHandle}
                    <span class="block truncate text-xs text-ink-faint">
                      @{feed.creatorHandle}
                    </span>
                  {/if}
                  {#if feed.description}
                    <span
                      class="mt-0.5 block line-clamp-2 break-words text-xs leading-relaxed text-ink-muted"
                    >
                      {feed.description}
                    </span>
                  {/if}
                </span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}
</div>
