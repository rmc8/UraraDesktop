<script lang="ts">
  import { Spinner } from "$lib/components/ui/spinner";
  import DeckColumnHeader from "../deck/DeckColumnHeader.svelte";
  import LazyPostCard from "../post/LazyPostCard.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { toAppError } from "$lib/domain/errors";
  import { searchPosts } from "$lib/api/search";
  import { mapPosts } from "$lib/domain/timelineFeed";
  import type { TimelinePost } from "$lib/domain/post";
  import {
    columnWidth,
    type DeckTopicColumn,
  } from "$lib/domain/deckModel";
  import { displayColumnTitle } from "$lib/domain/deckPresentation";
  import { t } from "$lib/state/i18n.svelte";
  import { layout } from "$lib/state/layout.svelte";
  import { nav } from "$lib/state/navigation.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/domain/scrollMemory";

  let {
    column,
    index,
    preview = false,
  }: { column: DeckTopicColumn; index: number; preview?: boolean } = $props();

  type TopicTab = "top" | "latest";
  const tabs: { id: TopicTab; labelKey: string }[] = [
    { id: "top", labelKey: "topic.top" },
    { id: "latest", labelKey: "topic.latest" },
  ];

  let tab = $state<TopicTab>("top");
  let posts = $state<TimelinePost[]>([]);
  let cursor = $state<string | null>(null);
  let status = $state<"idle" | "loading" | "ready" | "error">("idle");
  let error = $state("");
  let loadingMore = $state(false);
  let loadMoreError = $state("");
  let requestId = 0;
  let loadedKey = "";
  let reloadKey = $state(0);

  const width = $derived(columnWidth(column));
  const title = $derived(displayColumnTitle(column.title) || column.target);
  const scrollKey = $derived(
    accountScrollKey(auth.account?.did, `column:${column.id}`),
  );

  $effect(() => {
    const currentTopic = column.target;
    const currentTab = tab;
    const selection = auth.selection;
    const authStatus = auth.status;
    const retry = reloadKey;
    const key = `${currentTopic}\n${currentTab}\n${selection}\n${authStatus}\n${retry}`;
    if (key === loadedKey) return;
    loadedKey = key;
    const token = ++requestId;
    posts = [];
    cursor = null;
    error = "";
    loadingMore = false;
    loadMoreError = "";
    if (!isTauriRuntime() || authStatus !== "ready") {
      status = "idle";
      return;
    }
    status = "loading";
    void searchPosts(currentTopic, null, { sort: currentTab })
      .then((page) => {
        if (token !== requestId) return;
        posts = mapPosts(page.posts);
        cursor = page.cursor ?? null;
        status = "ready";
      })
      .catch((cause) => {
        if (token !== requestId) return;
        error = toAppError(cause, "search").detail ?? "";
        status = "error";
      });
  });

  async function loadMore() {
    if (loadingMore || !cursor || status !== "ready") return;
    const token = requestId;
    const currentTopic = column.target;
    const currentTab = tab;
    loadingMore = true;
    loadMoreError = "";
    try {
      const page = await searchPosts(currentTopic, cursor, {
        sort: currentTab,
      });
      if (token !== requestId) return;
      const existing = new Set(posts.map((post) => post.id));
      posts = [
        ...posts,
        ...mapPosts(page.posts).filter((post) => !existing.has(post.id)),
      ];
      cursor = page.cursor ?? null;
    } catch (cause) {
      if (token === requestId) {
        loadMoreError = toAppError(cause, "search").detail ?? "";
      }
    } finally {
      if (token === requestId) loadingMore = false;
    }
  }
</script>

<div
  data-column-id={column.id}
  style={`width:${width}px;min-width:${width}px`}
  class="flex shrink-0 flex-col border-r border-line last:border-r-0"
>
  <DeckColumnHeader
    {column}
    {index}
    {title}
    count={status === "ready" ? posts.length : null}
    {preview}
    refresh={() => {
      reloadKey += 1;
    }}
    refreshing={status === "loading"}
  />

  <header class="shrink-0 border-b border-line bg-canvas">
    <div class="px-4 py-2">
      <ToggleGroup.Root
        type="single"
        value={tab}
        onValueChange={(value) => {
          if (value === "top" || value === "latest") tab = value;
        }}
        variant="outline"
        size="sm"
        aria-label={column.target}
      >
        {#each tabs as item (item.id)}
          <ToggleGroup.Item value={item.id}>
            {t(item.labelKey)}
          </ToggleGroup.Item>
        {/each}
      </ToggleGroup.Root>
    </div>
  </header>

  <div
    {@attach scrollMemory(scrollKey)}
    class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto"
  >
    {#if preview || !isTauriRuntime() || (auth.status !== "ready" && !isAuthInProgress())}
      <TimelineState message={t("timeline.signedOut")} />
    {:else if auth.status !== "ready"}
      <TimelineState loading message={t("timeline.loading")} />
    {:else if status === "loading" || status === "idle"}
      <TimelineState loading message={t("search.loading")} />
    {:else if status === "error"}
      <TimelineState
        message={t("search.error", { detail: error })}
        onRetry={() => {
          reloadKey += 1;
        }}
      />
    {:else if posts.length === 0}
      <TimelineState message={t("search.empty")} />
    {:else}
      <div>
        {#each posts as post, postIndex (post.id)}
          <LazyPostCard
            {post}
            compact
            eager={postIndex < 6}
            active={nav.view.kind === "home" && layout.mode === "deck"}
          />
        {/each}
      </div>
      {#if cursor}
        <div class="flex flex-col items-center gap-2 px-4 py-3">
          {#if loadMoreError}
            <p class="text-xs text-ink-faint">
              {t("search.error", { detail: loadMoreError })}
            </p>
          {/if}
          <Button
            variant="outline"
            size="sm"
            disabled={loadingMore}
            onclick={() => void loadMore()}
            class="h-8 gap-1.5 rounded-lg border-line px-3 text-xs"
          >
            {#if loadingMore}
              <Spinner class="size-3.5 animate-spin" />
            {/if}
            {loadingMore ? t("timeline.loadingMore") : t("common.loadMore")}
          </Button>
        </div>
      {/if}
    {/if}
  </div>
</div>
