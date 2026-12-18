<script lang="ts">
  import { untrack } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import Compass from "@lucide/svelte/icons/compass";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import Plus from "@lucide/svelte/icons/plus";
  import SearchIcon from "@lucide/svelte/icons/search";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import TimelineState from "../post/TimelineState.svelte";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import {
    goBack,
    navigate,
    openFeedView,
  } from "$lib/state/navigation.svelte";
  import { exploreState, loadExploreFeeds } from "$lib/state/explore.svelte";
  import {
    openCreateStarterPack,
    starterPackSearchState,
    searchStarterPacks,
  } from "$lib/state/starterPack.svelte";
  import { cn } from "$lib/domain/utils";

  let mode = $state<"feeds" | "packs">("feeds");
  let filter = $state("");
  let packsQuery = $state("");
  const packs = $derived(starterPackSearchState.packs);
  const packsEmpty = $derived(
    isTauriRuntime() && auth.status === "ready" && starterPackSearchState.status === "ready",
  );
  const canSearch = $derived(
    isTauriRuntime() &&
      auth.status === "ready" &&
      starterPackSearchState.status !== "loading",
  );
  const canSearchFeeds = $derived(
    isTauriRuntime() && auth.status === "ready" && exploreState.status !== "loading",
  );

  const filteredFeeds = $derived.by(() => {
    const needle = filter.trim().toLowerCase();
    if (!needle) return exploreState.feeds;
    return exploreState.feeds.filter((feed) =>
      `${feed.title} ${feed.description ?? ""} ${feed.creatorHandle ?? ""}`
        .toLowerCase()
        .includes(needle),
    );
  });

  $effect(() => {
    const ready = isTauriRuntime() && auth.status === "ready";
    if (!ready) return;
    untrack(() => void loadExploreFeeds());
  });
</script>

<main class="flex min-w-0 flex-1">
  <section class="flex min-w-0 flex-1 flex-col border-r border-line">
    <header class="shrink-0 border-b border-line bg-canvas">
      <div class="mx-auto flex h-11 w-full max-w-content items-center gap-1 px-6">
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("profile.back")}
          title={t("profile.back")}
          onclick={goBack}
          class="size-8 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink"
        >
          <ArrowLeft />
        </Button>
        <h1 class="min-w-0 flex-1 truncate text-sm font-semibold">
          {t("search.explore")}
        </h1>
      </div>
    </header>

    <div class="flex-1 overflow-y-auto">
      <div class="mx-auto w-full max-w-content px-6 py-5">
        <div
          class="mb-3 grid grid-cols-2 gap-1 rounded-lg border border-line bg-panel-2 p-1"
          role="group"
          aria-label={t("explore.tabsLabel")}
        >
          <button
            type="button"
            aria-pressed={mode === "feeds"}
            onclick={() => (mode = "feeds")}
            class={cn(
              "h-8 rounded-md px-2 text-xs transition-colors",
              mode === "feeds"
                ? "bg-brand-soft font-medium text-brand"
                : "text-ink-muted hover:bg-canvas hover:text-ink",
            )}
          >
            {t("explore.tabFeeds")}
          </button>
          <button
            type="button"
            aria-pressed={mode === "packs"}
            onclick={() => (mode = "packs")}
            class={cn(
              "h-8 rounded-md px-2 text-xs transition-colors",
              mode === "packs"
                ? "bg-brand-soft font-medium text-brand"
                : "text-ink-muted hover:bg-canvas hover:text-ink",
            )}
          >
            {t("explore.tabStarterPacks")}
          </button>
        </div>

        {#if mode === "feeds"}
          <div class="relative">
            <SearchIcon
              class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 size-4 text-ink-faint"
            />
            <Input
              type="search"
              bind:value={filter}
              placeholder={t("explore.searchPlaceholder")}
              aria-label={t("explore.searchPlaceholder")}
              class="h-10 rounded-lg border-line bg-panel-2 pl-9 pr-3 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
            />
          </div>

          {#if !isTauriRuntime() ||
            (auth.status !== "ready" && !isAuthInProgress())}
            <TimelineState message={t("timeline.signedOut")} />
          {:else if auth.status !== "ready"}
            <TimelineState loading message={t("timeline.loading")} />
          {:else if exploreState.status === "loading" && exploreState.feeds.length === 0}
            <div class="flex items-center justify-center gap-2 py-10 text-xs text-ink-faint">
              <LoaderCircle class="size-4 animate-spin" />
              {t("timeline.loading")}
            </div>
          {:else if exploreState.status === "error" && exploreState.feeds.length === 0}
            <div class="flex flex-col items-center gap-2 py-10">
              <p class="text-xs leading-relaxed text-ink-faint">
                {t("search.exploreError", {
                  detail: exploreState.error?.detail ?? "",
                })}
              </p>
              <Button
                variant="outline"
                size="sm"
                class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                onclick={() => void loadExploreFeeds(true)}
              >
                {t("timeline.retry")}
              </Button>
            </div>
          {:else if filteredFeeds.length === 0}
            <TimelineState message={t("explore.empty")} />
          {:else}
            <ul class="mt-4 flex flex-col gap-1">
              {#each filteredFeeds as feed (feed.uri)}
                <li>
                  <button
                    type="button"
                    onclick={() =>
                      openFeedView({ kind: "feed", uri: feed.uri }, feed.title)}
                    class="flex w-full items-start gap-3 rounded-lg px-2 py-2.5 text-left transition-colors hover:bg-panel-2"
                  >
                    {#if feed.avatar}
                      <img
                        src={feed.avatar}
                        alt=""
                        loading="lazy"
                        decoding="async"
                        class="size-10 shrink-0 rounded-lg bg-panel-2 object-cover"
                      />
                    {:else}
                      <span class="grid size-10 shrink-0 place-items-center rounded-lg bg-panel-2 text-ink-faint">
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
                        <span class="mt-0.5 block line-clamp-2 break-words text-xs leading-relaxed text-ink-muted">
                          {feed.description}
                        </span>
                      {/if}
                    </span>
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        {:else}
          <form
            onsubmit={(event) => {
              event.preventDefault();
              void searchStarterPacks(packsQuery);
            }}
            class="flex items-center gap-2"
          >
            <div class="relative flex-1">
              <SearchIcon
                class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 size-4 text-ink-faint"
              />
              <Input
                type="search"
                bind:value={packsQuery}
                placeholder={t("explore.packsPlaceholder")}
                aria-label={t("explore.packsPlaceholder")}
                class="h-10 rounded-lg border-line bg-panel-2 pl-9 pr-3 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
              />
            </div>
            <Button
              type="submit"
              size="sm"
              disabled={!canSearchFeeds || !packsQuery.trim()}
              class="h-10 rounded-lg px-4 text-sm font-medium"
            >
              {t("explore.packsSearch")}
            </Button>
            <Button
              type="button"
              variant="outline"
              size="sm"
              onclick={openCreateStarterPack}
              class="h-10 gap-1.5 rounded-lg border-line px-3 text-sm"
            >
              <Plus data-icon="inline-start" />
              {t("starterPack.create")}
            </Button>
          </form>

          <div class="mt-4">
            {#if !isTauriRuntime() ||
              (auth.status !== "ready" && !isAuthInProgress())}
              <TimelineState message={t("timeline.signedOut")} />
            {:else if auth.status !== "ready"}
              <TimelineState loading message={t("timeline.loading")} />
            {:else if starterPackSearchState.status === "loading"}
              <div class="flex items-center justify-center gap-2 py-10 text-xs text-ink-faint">
                <LoaderCircle class="size-4 animate-spin" />
                {t("timeline.loading")}
              </div>
            {:else if starterPackSearchState.status === "error"}
              <div class="flex flex-col items-center gap-2 py-10">
                <p class="text-xs leading-relaxed text-ink-faint">
                  {t("explore.packsError", {
                    detail: starterPackSearchState.error?.detail ?? "",
                  })}
                </p>
                <Button
                  variant="outline"
                  size="sm"
                  class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                  onclick={() => void searchStarterPacks(starterPackSearchState.query)}
                >
                  {t("timeline.retry")}
                </Button>
              </div>
            {:else if starterPackSearchState.status === "idle"}
              <p class="py-8 text-center text-sm text-ink-faint">
                {t("explore.packsHint")}
              </p>
            {:else if packs.length === 0 && packsEmpty}
              <TimelineState message={t("explore.packsEmpty")} />
            {:else if canSearch}
              <ul class="flex flex-col gap-1">
                {#each packs as pack (pack.uri)}
                  <li>
                    <button
                      type="button"
                      onclick={() => navigate({ kind: "starterPack", uri: pack.uri })}
                      class="flex w-full items-start gap-3 rounded-lg px-2 py-2.5 text-left transition-colors hover:bg-panel-2"
                    >
                      {#if pack.creatorAvatar}
                        <img
                          src={pack.creatorAvatar}
                          alt=""
                          loading="lazy"
                          decoding="async"
                          class="size-10 shrink-0 rounded-full bg-panel-2 object-cover"
                        />
                      {:else}
                        <span class="grid size-10 shrink-0 place-items-center rounded-full bg-panel-2 text-xs font-medium text-ink-muted">
                          {[...pack.name][0]?.toUpperCase() || "S"}
                        </span>
                      {/if}
                      <span class="min-w-0 flex-1">
                        <span class="block truncate text-sm font-medium text-ink">
                          {pack.name}
                        </span>
                        <span class="block truncate text-xs text-ink-faint">
                          @{pack.creatorHandle}
                          {#if typeof pack.joinedAllTimeCount === "number"}
                            · {t("starterPack.joinCount", {
                              count: pack.joinedAllTimeCount,
                            })}
                          {/if}
                        </span>
                        {#if pack.description}
                          <span class="mt-0.5 block line-clamp-2 break-words text-xs leading-relaxed text-ink-muted">
                            {pack.description}
                          </span>
                        {/if}
                      </span>
                    </button>
                  </li>
                {/each}
              </ul>
            {/if}
          </div>
        {/if}
      </div>
    </div>
  </section>
</main>
