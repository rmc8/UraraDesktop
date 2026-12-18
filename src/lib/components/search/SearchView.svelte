<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import SearchIcon from "@lucide/svelte/icons/search";
  import PostCard from "../post/PostCard.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import SearchIdlePanel from "./SearchIdlePanel.svelte";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import * as Tabs from "$lib/components/ui/tabs";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { navigate } from "$lib/state/navigation.svelte";
  import {
    loadMoreSearch,
    runSearch,
    searchState,
  } from "$lib/state/search.svelte";
  import type { SearchTab } from "$lib/domain/searchModel";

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

  let sentinel = $state<HTMLDivElement | null>(null);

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

{#snippet loadMoreFooter()}
  {#if searchState.loadingMore ||
    searchState.loadMoreError ||
    activeCursor}
    <div class="flex flex-col items-center gap-2 px-6 py-4">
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
{/snippet}

{#snippet actorRow(actor: { did: string; handle: string; displayName?: string | null; avatar?: string | null; description?: string | null })}
  {@const name = actor.displayName?.trim() || actor.handle}
  <button
    type="button"
    onclick={() => navigate({ kind: "profile", actor: actor.did })}
    class="flex w-full items-start gap-3 border-b border-line px-6 py-4 text-left transition-colors hover:bg-panel-2/60"
  >
    {#if actor.avatar}
      <img
        src={actor.avatar}
        alt=""
        loading="lazy"
        class="size-10 shrink-0 rounded-full bg-panel-2 object-cover"
      />
    {:else}
      <span
        class="grid size-10 shrink-0 place-items-center rounded-full bg-panel-2 text-sm font-medium text-ink-muted"
      >
        {[...name][0]?.toUpperCase() || "U"}
      </span>
    {/if}
    <span class="min-w-0 flex-1">
      <span class="block truncate text-sm font-medium">{name}</span>
      <span class="block truncate text-xs text-ink-faint">@{actor.handle}</span>
      {#if actor.description}
        <span class="mt-1 block line-clamp-2 text-sm leading-relaxed text-ink-muted">
          {actor.description}
        </span>
      {/if}
    </span>
  </button>
{/snippet}

<main class="flex min-w-0 flex-1">
  <section class="flex min-w-0 flex-1 flex-col border-r border-line">
    <header class="shrink-0 border-b border-line bg-canvas">
      <div class="mx-auto w-full max-w-content px-6 py-3">
        <form
          onsubmit={(event) => {
            event.preventDefault();
            void runSearch();
          }}
          class="flex items-center gap-2"
        >
          <div class="relative flex-1">
            <SearchIcon
              class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-ink-faint"
            />
            <Input
              type="search"
              data-search-input=""
              bind:value={searchState.query}
              placeholder={t("search.placeholder")}
              aria-label={t("search.placeholder")}
              class="h-10 rounded-lg border-line bg-panel-2 pl-9 pr-3 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
            />
          </div>
          <Button
            type="submit"
            size="sm"
            disabled={!isTauriRuntime() ||
              auth.status !== "ready" ||
              searchState.query.trim().length === 0}
            class="h-10 rounded-lg px-4 text-sm font-medium"
          >
            {t("nav.search")}
          </Button>
        </form>
        {#if isTauriRuntime() && auth.status === "ready"}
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
        {/if}
      </div>
    </header>

    <div class="flex-1 overflow-y-auto">
      <div class="mx-auto w-full max-w-content">
        {#if !isTauriRuntime() ||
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
          <SearchIdlePanel
            showExplore
            currentQuery={searchState.query}
            onSelect={(query) => void runSearch(query)}
          />
        {:else if activeEmpty}
          <TimelineState message={t("search.empty")} />
        {:else if searchState.tab === "posts"}
          <div>
            {#each searchState.posts as post (post.id)}
              <PostCard {post} />
            {/each}
          </div>
          {@render loadMoreFooter()}
        {:else}
          <div>
            {#each searchState.actors as actor (actor.did)}
              {@render actorRow(actor)}
            {/each}
          </div>
          {@render loadMoreFooter()}
        {/if}
      </div>
    </div>
  </section>
</main>
