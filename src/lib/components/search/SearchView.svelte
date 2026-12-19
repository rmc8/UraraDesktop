<script lang="ts">
  import { Spinner } from "$lib/components/ui/spinner";
  import ListFilter from "@lucide/svelte/icons/list-filter";
  import SearchIcon from "@lucide/svelte/icons/search";
  import LazyPostCard from "../post/LazyPostCard.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import VerifiedBadge from "../profile/VerifiedBadge.svelte";
  import SearchIdlePanel from "./SearchIdlePanel.svelte";
  import { Button } from "$lib/components/ui/button";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import * as Select from "$lib/components/ui/select";
  import * as Tabs from "$lib/components/ui/tabs";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { navigate } from "$lib/state/navigation.svelte";
  import {
    loadMoreSearch,
    runSearch,
    searchState,
  } from "$lib/state/search.svelte";
  import { emptySearchFilters, type SearchPostSort, type SearchTab } from "$lib/domain/searchModel";
  import { LANGUAGE_OPTIONS } from "$lib/domain/composeModel";

  const sortOptions: { id: SearchPostSort; labelKey: string }[] = [
    { id: "", labelKey: "search.sortDefault" },
    { id: "latest", labelKey: "search.sortLatest" },
    { id: "top", labelKey: "search.sortTop" },
  ];
  const languageItems = $derived(
    LANGUAGE_OPTIONS.map((option) => ({
      value: option.id || "auto",
      label: t(option.labelKey),
    })),
  );
  const sortItems = $derived(
    sortOptions.map((option) => ({
      value: option.id || "default",
      label: t(option.labelKey),
    })),
  );

  let filtersOpen = $state(false);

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
          <Spinner class="animate-spin" />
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

{#snippet actorRow(actor: { did: string; handle: string; displayName?: string | null; avatar?: string | null; description?: string | null; verified?: boolean })}
  {@const name = actor.displayName?.trim() || actor.handle}
  <button
    type="button"
    onclick={() => navigate({ kind: "profile", actor: actor.did })}
    class="flex w-full items-start gap-3 border-b border-line px-6 py-4 text-left transition-colors hover:bg-ink/5"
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
      <span class="flex items-center gap-1 text-sm font-medium">
        <span class="truncate">{name}</span>
        {#if actor.verified}
          <VerifiedBadge />
        {/if}
      </span>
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
          <Button
            type="button"
            variant="outline"
            size="icon-sm"
            aria-label={t("search.filtersToggle")}
            title={t("search.filtersToggle")}
            aria-expanded={filtersOpen}
            onclick={() => (filtersOpen = !filtersOpen)}
            class="h-10 w-10 shrink-0 rounded-lg border-line bg-transparent text-ink-muted hover:bg-panel-2 hover:text-ink"
          >
            <ListFilter />
          </Button>
        </form>
        {#if filtersOpen}
          <div class="mt-3 grid grid-cols-2 gap-2 md:grid-cols-3">
            <label class="flex flex-col gap-1">
              <span class="text-xs text-ink-muted">{t("search.since")}</span>
              <Input
                type="date"
                value={searchState.filters.since}
                oninput={(event) =>
                  (searchState.filters.since = event.currentTarget.value)}
                class="h-8 rounded-lg border-line bg-panel-2 px-2 text-xs"
              />
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-xs text-ink-muted">{t("search.until")}</span>
              <Input
                type="date"
                value={searchState.filters.until}
                oninput={(event) =>
                  (searchState.filters.until = event.currentTarget.value)}
                class="h-8 rounded-lg border-line bg-panel-2 px-2 text-xs"
              />
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-xs text-ink-muted">{t("search.language")}</span>
              <Select.Root
                type="single"
                value={searchState.filters.lang || "auto"}
                items={languageItems}
                onValueChange={(value) =>
                  (searchState.filters.lang = value === "auto" ? "" : value)}
              >
                <Select.Trigger
                  class="w-full"
                  aria-label={t("search.language")}
                >
                  <Select.Value />
                </Select.Trigger>
                <Select.Content>
                  <Select.Group>
                    {#each LANGUAGE_OPTIONS as option (option.id)}
                      <Select.Item
                        value={option.id || "auto"}
                        label={t(option.labelKey)}
                      >
                        {t(option.labelKey)}
                      </Select.Item>
                    {/each}
                  </Select.Group>
                </Select.Content>
              </Select.Root>
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-xs text-ink-muted">{t("search.domain")}</span>
              <Input
                type="text"
                value={searchState.filters.domain}
                oninput={(event) =>
                  (searchState.filters.domain = event.currentTarget.value)}
                placeholder={t("search.domainPlaceholder")}
                class="h-8 rounded-lg border-line bg-panel-2 px-2 text-xs"
              />
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-xs text-ink-muted">{t("search.author")}</span>
              <Input
                type="text"
                value={searchState.filters.author}
                oninput={(event) =>
                  (searchState.filters.author = event.currentTarget.value)}
                placeholder={t("search.authorPlaceholder")}
                class="h-8 rounded-lg border-line bg-panel-2 px-2 text-xs"
              />
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-xs text-ink-muted">{t("search.mentions")}</span>
              <Input
                type="text"
                value={searchState.filters.mentions}
                oninput={(event) =>
                  (searchState.filters.mentions = event.currentTarget.value)}
                placeholder={t("search.mentionsPlaceholder")}
                class="h-8 rounded-lg border-line bg-panel-2 px-2 text-xs"
              />
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-xs text-ink-muted">{t("search.sort")}</span>
              <Select.Root
                type="single"
                value={searchState.filters.sort || "default"}
                items={sortItems}
                onValueChange={(value) =>
                  (searchState.filters.sort =
                    value === "default" ? "" : (value as SearchPostSort))}
              >
                <Select.Trigger class="w-full" aria-label={t("search.sort")}>
                  <Select.Value />
                </Select.Trigger>
                <Select.Content>
                  <Select.Group>
                    {#each sortOptions as option (option.id)}
                      <Select.Item
                        value={option.id || "default"}
                        label={t(option.labelKey)}
                      >
                        {t(option.labelKey)}
                      </Select.Item>
                    {/each}
                  </Select.Group>
                </Select.Content>
              </Select.Root>
            </label>
            <div
              class="flex items-center gap-2 md:col-span-2 md:self-end md:pb-1 text-xs text-ink-muted"
            >
              <Checkbox
                id="search-exact-phrase"
                checked={searchState.filters.exactPhrase}
                onCheckedChange={(checked) =>
                  (searchState.filters.exactPhrase = checked)}
                aria-label={t("search.exactPhrase")}
              />
              <Label for="search-exact-phrase" class="font-normal text-xs">
                {t("search.exactPhrase")}
              </Label>
            </div>
            <div class="flex items-end md:col-span-3 md:justify-end">
              <button
                type="button"
                onclick={() => (searchState.filters = emptySearchFilters())}
                class="rounded-md px-2 py-1 text-xs text-ink-faint transition-colors hover:text-ink"
              >
                {t("search.clearFilters")}
              </button>
            </div>
          </div>
        {/if}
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
            {#each searchState.posts as post, index (post.id)}
              <LazyPostCard {post} eager={index < 8} />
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
