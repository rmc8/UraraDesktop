<script lang="ts">
  import { untrack } from "svelte";
  import Composer from "$lib/components/Composer.svelte";
  import ComposerDialog from "$lib/components/ComposerDialog.svelte";
  import DeckView from "$lib/components/DeckView.svelte";
  import PostCard from "$lib/components/PostCard.svelte";
  import RightRail from "$lib/components/RightRail.svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import TimelineLoadMore from "$lib/components/TimelineLoadMore.svelte";
  import TimelineState from "$lib/components/TimelineState.svelte";
  import * as Tabs from "$lib/components/ui/tabs";
  import { auth, isTauriRuntime, refreshSession } from "$lib/auth.svelte";
  import { deck } from "$lib/deck.svelte";
  import { getDemoPosts } from "$lib/demo";
  import { t } from "$lib/i18n.svelte";
  import { layout } from "$lib/layout.svelte";
  import { clearSavedFeeds } from "$lib/savedFeeds.svelte";
  import {
    clearTimeline,
    loadColumnTimeline,
    loadColumnTimelinesIfIdle,
    loadTimeline,
    refreshAllTimelines,
    restartTimelineStream,
    startTimelineStream,
    stopTimelineStream,
    syncDeckColumns,
    timelineFor,
    type FeedKind,
  } from "$lib/timeline.svelte";

  let activeTab = $state<FeedKind>("following");
  let composerOpen = $state(false);

  const preview = !isTauriRuntime();
  const demoPosts = $derived(preview ? getDemoPosts() : []);
  const activeTimeline = $derived(timelineFor(activeTab));
  const posts = $derived(preview ? demoPosts : activeTimeline.posts);

  type FeedState =
    | "preview"
    | "loading"
    | "signed-out"
    | "error"
    | "empty"
    | "ready";

  function isAuthBusy(): boolean {
    return (
      auth.status === "restoring" ||
      auth.status === "starting" ||
      auth.status === "waiting" ||
      auth.status === "exchanging" ||
      auth.status === "signingIn"
    );
  }

  const feedState = $derived.by((): FeedState => {
    if (preview) return "preview";
    if (isAuthBusy()) return "loading";
    if (auth.status !== "ready") return "signed-out";
    if (activeTimeline.status === "error") return "error";
    if (activeTimeline.status === "ready") {
      return activeTimeline.posts.length === 0 ? "empty" : "ready";
    }
    return "loading";
  });

  const errorDetail = $derived(activeTimeline.error?.detail ?? "");

  function loadAllFeeds(): void {
    syncDeckColumns(deck.columns);
    void loadTimeline("following");
    void loadTimeline("discover");
    for (const column of deck.columns) {
      void loadColumnTimeline(column.id);
    }
  }

  let loadedSelection: number | null = null;

  $effect(() => {
    if (preview) return;
    const status = auth.status;
    const selection = auth.selection;
    if (status === "ready" && auth.account) {
      if (loadedSelection !== selection) {
        loadedSelection = selection;
        untrack(() => {
          clearSavedFeeds();
          clearTimeline();
          loadAllFeeds();
        });
      }
    } else if (
      status !== "restoring" &&
      status !== "starting" &&
      status !== "waiting" &&
      status !== "exchanging" &&
      status !== "signingIn"
    ) {
      loadedSelection = null;
      untrack(() => {
        clearSavedFeeds();
        clearTimeline();
      });
    }
  });

  $effect(() => {
    if (preview) return;
    const columns = deck.columns;
    untrack(() => {
      syncDeckColumns(columns);
      loadColumnTimelinesIfIdle(columns);
    });
  });

  $effect(() => {
    if (preview || auth.status !== "ready") return;
    void startTimelineStream();
    return () => {
      void stopTimelineStream();
    };
  });

  let streamSelection: number | null = null;

  $effect(() => {
    if (preview || auth.status !== "ready") {
      streamSelection = null;
      return;
    }
    const selection = auth.selection;
    if (streamSelection !== null && streamSelection !== selection) {
      void restartTimelineStream();
    }
    streamSelection = selection;
  });

  const SESSION_REFRESH_INTERVAL_MS = 15 * 60_000;

  $effect(() => {
    if (preview || auth.status !== "ready" || !auth.account) return;
    const timer = window.setInterval(() => {
      if (document.visibilityState === "visible") void refreshSession(true);
    }, SESSION_REFRESH_INTERVAL_MS);
    return () => window.clearInterval(timer);
  });

  const REFRESH_INTERVAL_MS = 20_000;

  $effect(() => {
    if (preview || auth.status !== "ready") return;
    const refreshVisible = () => {
      if (document.visibilityState === "visible") refreshAllTimelines();
    };
    const interval = window.setInterval(refreshVisible, REFRESH_INTERVAL_MS);
    window.addEventListener("focus", refreshVisible);
    document.addEventListener("visibilitychange", refreshVisible);
    return () => {
      window.clearInterval(interval);
      window.removeEventListener("focus", refreshVisible);
      document.removeEventListener("visibilitychange", refreshVisible);
    };
  });
</script>

<div class="flex h-screen overflow-hidden">
  <Sidebar onCompose={() => (composerOpen = true)} />

  {#if layout.mode === "deck"}
    <main class="flex min-w-0 flex-1">
      {#if preview || auth.status === "ready"}
        <DeckView {preview} />
      {:else if isAuthBusy()}
        <TimelineState loading message={t("timeline.loading")} />
      {:else}
        <TimelineState message={t("timeline.signedOut")} />
      {/if}
    </main>
  {:else}
    <main class="flex min-w-0 flex-1">
      <section class="flex min-w-0 flex-1 flex-col border-r border-line">
        <div
          class="flex shrink-0 items-center border-b border-line bg-canvas"
        >
          <div class="mx-auto w-full max-w-[720px] px-6">
            <Tabs.Root
              value={activeTab}
              onValueChange={(value) => (activeTab = value as FeedKind)}
            >
              <Tabs.List
                variant="line"
                class="h-11 w-auto justify-start gap-1 rounded-none p-0"
              >
                <Tabs.Trigger
                  value="following"
                  class="h-full flex-none px-3 text-sm font-normal text-ink-muted after:bg-brand hover:text-ink data-active:font-medium data-active:text-ink"
                >
                  {t("tabs.following")}
                </Tabs.Trigger>
                <Tabs.Trigger
                  value="discover"
                  class="h-full flex-none px-3 text-sm font-normal text-ink-muted after:bg-brand hover:text-ink data-active:font-medium data-active:text-ink"
                >
                  {t("tabs.discover")}
                </Tabs.Trigger>
              </Tabs.List>
            </Tabs.Root>
          </div>
        </div>

        <div class="flex-1 overflow-y-auto">
          <div class="mx-auto w-full max-w-[720px]">
            <div class="border-b border-line px-6 py-4">
              <Composer />
            </div>

            {#if feedState === "preview" || feedState === "ready"}
              <div>
                {#each posts as post (post.id)}
                  <PostCard {post} />
                {/each}
              </div>
              <TimelineLoadMore feed={activeTab} />
            {:else if feedState === "loading"}
              <TimelineState loading message={t("timeline.loading")} />
            {:else if feedState === "error"}
              <TimelineState
                message={t("timeline.error", { detail: errorDetail })}
                onRetry={() => void loadTimeline(activeTab)}
              />
            {:else if feedState === "signed-out"}
              <TimelineState message={t("timeline.signedOut")} />
            {:else}
              <TimelineState message={t("timeline.empty")} />
            {/if}
          </div>
        </div>
      </section>

      <RightRail />
    </main>
  {/if}
</div>

<ComposerDialog bind:open={composerOpen} />
