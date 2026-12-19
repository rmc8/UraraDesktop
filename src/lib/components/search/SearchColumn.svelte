<script lang="ts">
  import { Spinner } from "$lib/components/ui/spinner";
  import SearchIcon from "@lucide/svelte/icons/search";
  import DeckColumnHeader from "../deck/DeckColumnHeader.svelte";
  import { isRendered } from "$lib/domain/visibility";
  import LazyPostCard from "../post/LazyPostCard.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import SearchIdlePanel from "./SearchIdlePanel.svelte";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import * as Tabs from "$lib/components/ui/tabs";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { columnWidth, type DeckUtilityColumn } from "$lib/domain/deckModel";
  import { displayColumnTitle } from "$lib/domain/deckPresentation";
  import { t } from "$lib/state/i18n.svelte";
  import { layout } from "$lib/state/layout.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/domain/scrollMemory";
  import { nav, openProfileView } from "$lib/state/navigation.svelte";
  import {
    loadMoreColumnSearch,
    runColumnSearch,
    searchColumnState,
  } from "$lib/state/search.svelte";
  import type { SearchTab } from "$lib/domain/searchModel";

  let {
    column,
    index,
    preview = false,
  }: { column: DeckUtilityColumn; index: number; preview?: boolean } = $props();

  const searchSlot = $derived(searchColumnState(column.id));

  const width = $derived(columnWidth(column));
  const scrollKey = $derived(
    accountScrollKey(auth.account?.did, `column:${column.id}`),
  );
  const activeCursor = $derived(
    searchSlot.tab === "posts"
      ? searchSlot.postsCursor
      : searchSlot.actorsCursor,
  );
  const activeEmpty = $derived(
    searchSlot.tab === "posts"
      ? searchSlot.posts.length === 0
      : searchSlot.actors.length === 0,
  );
  const resultCount = $derived(
    searchSlot.status !== "ready"
      ? null
      : searchSlot.tab === "posts"
        ? searchSlot.posts.length
        : searchSlot.actors.length,
  );

  let sentinel = $state<HTMLDivElement | null>(null);
  let restoredTitleFor = "";

  // Restore the last saved query when a persisted search column mounts.
  $effect(() => {
    if (preview || restoredTitleFor === column.id) return;
    const saved = displayColumnTitle(column.title);
    if (!saved) return;
    restoredTitleFor = column.id;
    const slot = searchColumnState(column.id);
    if (slot.submitted || slot.status !== "idle") return;
    slot.query = saved;
    void runColumnSearch(column.id, saved);
  });

  function submitSearch(event: SubmitEvent) {
    event.preventDefault();
    if (!searchSlot.query.trim()) return;
    void runColumnSearch(column.id);
  }

  $effect(() => {
    const target = sentinel;
    const tab = searchSlot.tab;
    const cursor = activeCursor;
    if (
      !target ||
      searchSlot.status !== "ready" ||
      !cursor ||
      searchSlot.loadingMore ||
      searchSlot.loadMoreError
    ) {
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (
          entries.some((entry) => entry.isIntersecting) &&
          isRendered(target)
        ) {
          void loadMoreColumnSearch(column.id, tab);
        }
      },
      { rootMargin: "400px 0px" },
    );
    observer.observe(target);
    return () => observer.disconnect();
  });
</script>

{#snippet actorRow(actor: {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  description?: string | null;
})}
  {@const name = actor.displayName?.trim() || actor.handle}
  <button
    type="button"
    onclick={() => openProfileView(actor.did)}
    class="flex w-full items-start gap-2.5 border-b border-line px-4 py-3 text-left transition-colors hover:bg-ink/5"
  >
    {#if actor.avatar}
      <img
        src={actor.avatar}
        alt=""
        loading="lazy"
        class="size-9 shrink-0 rounded-full bg-panel-2 object-cover"
      />
    {:else}
      <span
        class="grid size-9 shrink-0 place-items-center rounded-full bg-panel-2 text-sm font-medium text-ink-muted"
      >
        {[...name][0]?.toUpperCase() || "U"}
      </span>
    {/if}
    <span class="min-w-0 flex-1">
      <span class="block truncate text-sm font-medium">{name}</span>
      <span class="block truncate text-xs text-ink-faint">@{actor.handle}</span>
      {#if actor.description}
        <span
          class="mt-0.5 block line-clamp-2 break-words text-xs leading-relaxed text-ink-muted"
        >
          {actor.description}
        </span>
      {/if}
    </span>
  </button>
{/snippet}

<div
  data-column-id={column.id}
  style={`width:${width}px;min-width:${width}px`}
  class="flex shrink-0 flex-col border-r border-line last:border-r-0"
>
  <DeckColumnHeader
    {column}
    {index}
    title={searchSlot.submitted ||
      displayColumnTitle(column.title) ||
      t("nav.search")}
    count={resultCount}
    {preview}
    refresh={searchSlot.submitted
      ? () => void runColumnSearch(column.id, searchSlot.submitted)
      : undefined}
    refreshing={searchSlot.status === "loading"}
  />

  <header class="shrink-0 border-b border-line bg-canvas">
    <div class="px-4 py-3">
      <form onsubmit={submitSearch} class="flex items-center gap-2">
        <div class="relative min-w-0 flex-1">
          <SearchIcon
            class="pointer-events-none absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-ink-faint"
          />
          <Input
            type="search"
            data-search-input=""
            value={searchSlot.query}
            oninput={(event) => (searchSlot.query = event.currentTarget.value)}
            placeholder={t("search.placeholder")}
            aria-label={t("search.placeholder")}
            class="h-9 rounded-lg border-line bg-panel-2 pl-8 pr-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
          />
        </div>
        <Button
          type="submit"
          size="sm"
          disabled={preview ||
            !isTauriRuntime() ||
            auth.status !== "ready" ||
            searchSlot.query.trim().length === 0}
          class="h-9 shrink-0 rounded-lg px-3 text-sm font-medium"
        >
          {t("nav.search")}
        </Button>
      </form>
      <Tabs.Root
        value={searchSlot.tab}
        onValueChange={(value) => (searchSlot.tab = value as SearchTab)}
      >
        <Tabs.List
          variant="line"
          class="mt-2 h-9 w-auto justify-start gap-1 rounded-none p-0"
        >
          <Tabs.Trigger
            value="posts"
            class="h-full flex-none px-3 text-sm font-normal text-ink-muted after:bg-brand hover:text-ink data-active:font-medium data-active:text-ink"
          >
            {t("search.tabPosts")}
          </Tabs.Trigger>
          <Tabs.Trigger
            value="people"
            class="h-full flex-none px-3 text-sm font-normal text-ink-muted after:bg-brand hover:text-ink data-active:font-medium data-active:text-ink"
          >
            {t("search.tabPeople")}
          </Tabs.Trigger>
        </Tabs.List>
      </Tabs.Root>
    </div>
  </header>

  <div
    {@attach scrollMemory(scrollKey)}
    class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto"
  >
    {#if preview ||
      !isTauriRuntime() ||
      (auth.status !== "ready" && !isAuthInProgress())}
      <TimelineState message={t("timeline.signedOut")} />
    {:else if auth.status !== "ready"}
      <TimelineState loading message={t("timeline.loading")} />
    {:else if searchSlot.status === "loading"}
      <TimelineState loading message={t("search.loading")} />
    {:else if searchSlot.status === "error"}
      <TimelineState
        message={t("search.error", {
          detail: searchSlot.error?.detail ?? "",
        })}
        onRetry={() => void runColumnSearch(column.id, searchSlot.submitted)}
      />
    {:else if searchSlot.status === "idle"}
      <SearchIdlePanel
        compact
        showExplore
        currentQuery={searchSlot.query}
        onSelect={(query) => void runColumnSearch(column.id, query)}
      />
    {:else if activeEmpty}
      <TimelineState message={t("search.empty")} />
    {:else if searchSlot.tab === "posts"}
      <div>
        {#each searchSlot.posts as post, index (post.id)}
          <LazyPostCard
            {post}
            compact
            eager={index < 6}
            active={nav.view.kind === "home" && layout.mode === "deck"}
          />
        {/each}
      </div>
    {:else}
      <div>
        {#each searchSlot.actors as actor (actor.did)}
          {@render actorRow(actor)}
        {/each}
      </div>
    {/if}

    {#if searchSlot.status === "ready" &&
      (searchSlot.loadingMore || searchSlot.loadMoreError || activeCursor)}
      <div class="flex flex-col items-center gap-2 px-4 py-3">
        <div bind:this={sentinel} class="h-px w-full" aria-hidden="true"></div>
        {#if searchSlot.loadingMore}
          <span class="flex items-center gap-2 text-xs text-ink-faint">
            <Spinner class="animate-spin" />
            {t("timeline.loadingMore")}
          </span>
        {:else if searchSlot.loadMoreError}
          <p class="text-xs text-ink-faint">
            {t("search.error", {
              detail: searchSlot.loadMoreError.detail ?? "",
            })}
          </p>
          <Button
            variant="outline"
            size="sm"
            class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
            onclick={() => void loadMoreColumnSearch(column.id, searchSlot.tab)}
          >
            {t("timeline.retry")}
          </Button>
        {/if}
      </div>
    {/if}
  </div>
</div>
