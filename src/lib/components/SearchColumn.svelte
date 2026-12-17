<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import SearchIcon from "@lucide/svelte/icons/search";
  import DeckColumnHeader from "./DeckColumnHeader.svelte";
  import PostCard from "./PostCard.svelte";
  import TimelineState from "./TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import * as Tabs from "$lib/components/ui/tabs";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/auth.svelte";
  import { columnWidth, type DeckUtilityColumn } from "$lib/deck.svelte";
  import { t } from "$lib/i18n.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/scrollMemory";
  import { openProfileView } from "$lib/navigation.svelte";
  import {
    loadMoreSearch,
    runSearch,
    searchState,
    type SearchTab,
  } from "$lib/search.svelte";

  let {
    column,
    index,
    preview = false,
  }: { column: DeckUtilityColumn; index: number; preview?: boolean } = $props();

  const width = $derived(columnWidth(column));
  const scrollKey = $derived(
    accountScrollKey(auth.account?.did, `column:${column.id}`),
  );
  const activeCursor = $derived(
    searchState.tab === "posts"
      ? searchState.postsCursor
      : searchState.actorsCursor,
  );
  const activeEmpty = $derived(
    searchState.tab === "posts"
      ? searchState.posts.length === 0
      : searchState.actors.length === 0,
  );
  const resultCount = $derived(
    searchState.status !== "ready"
      ? null
      : searchState.tab === "posts"
        ? searchState.posts.length
        : searchState.actors.length,
  );

  let sentinel = $state<HTMLDivElement | null>(null);

  function submitSearch(event: SubmitEvent) {
    event.preventDefault();
    if (!searchState.query.trim()) return;
    void runSearch();
  }

  $effect(() => {
    const target = sentinel;
    const tab = searchState.tab;
    const cursor = activeCursor;
    if (
      !target ||
      searchState.status !== "ready" ||
      !cursor ||
      searchState.loadingMore ||
      searchState.loadMoreError
    ) {
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          void loadMoreSearch(tab);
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
    class="flex w-full items-start gap-2.5 border-b border-line px-4 py-3 text-left transition-colors hover:bg-panel-2/60"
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
    title={t("nav.search")}
    count={resultCount}
    {preview}
    refresh={searchState.submitted
      ? () => void runSearch(searchState.submitted)
      : undefined}
    refreshing={searchState.status === "loading"}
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
            bind:value={searchState.query}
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
            searchState.query.trim().length === 0}
          class="h-9 shrink-0 rounded-lg px-3 text-sm font-medium"
        >
          {t("nav.search")}
        </Button>
      </form>
      <Tabs.Root
        value={searchState.tab}
        onValueChange={(value) => (searchState.tab = value as SearchTab)}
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
    use:scrollMemory={scrollKey}
    class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto"
  >
    {#if preview ||
      !isTauriRuntime() ||
      (auth.status !== "ready" && !isAuthInProgress())}
      <TimelineState message={t("timeline.signedOut")} />
    {:else if auth.status !== "ready"}
      <TimelineState loading message={t("timeline.loading")} />
    {:else if searchState.status === "loading"}
      <TimelineState loading message={t("search.loading")} />
    {:else if searchState.status === "error"}
      <TimelineState
        message={t("search.error", {
          detail: searchState.error?.detail ?? "",
        })}
        onRetry={() => void runSearch(searchState.submitted)}
      />
    {:else if searchState.status === "idle"}
      <TimelineState message={t("search.hint")} />
    {:else if activeEmpty}
      <TimelineState message={t("search.empty")} />
    {:else if searchState.tab === "posts"}
      <div>
        {#each searchState.posts as post (post.id)}
          <PostCard {post} compact />
        {/each}
      </div>
    {:else}
      <div>
        {#each searchState.actors as actor (actor.did)}
          {@render actorRow(actor)}
        {/each}
      </div>
    {/if}

    {#if searchState.status === "ready" &&
      (searchState.loadingMore || searchState.loadMoreError || activeCursor)}
      <div class="flex flex-col items-center gap-2 px-4 py-3">
        <div bind:this={sentinel} class="h-px w-full" aria-hidden="true"></div>
        {#if searchState.loadingMore}
          <span class="flex items-center gap-2 text-xs text-ink-faint">
            <LoaderCircle class="animate-spin" />
            {t("timeline.loadingMore")}
          </span>
        {:else if searchState.loadMoreError}
          <p class="text-xs text-ink-faint">
            {t("search.error", {
              detail: searchState.loadMoreError.detail ?? "",
            })}
          </p>
          <Button
            variant="outline"
            size="sm"
            class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
            onclick={() => void loadMoreSearch(searchState.tab)}
          >
            {t("timeline.retry")}
          </Button>
        {/if}
      </div>
    {/if}
  </div>
</div>
