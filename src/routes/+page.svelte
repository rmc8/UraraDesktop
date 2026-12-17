<script lang="ts">
  import { untrack } from "svelte";
  import Composer from "$lib/components/Composer.svelte";
  import DeckView from "$lib/components/DeckView.svelte";
  import PostCard from "$lib/components/PostCard.svelte";
  import RightRail from "$lib/components/RightRail.svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import TimelineLoadMore from "$lib/components/TimelineLoadMore.svelte";
  import TimelineState from "$lib/components/TimelineState.svelte";
  import * as Tabs from "$lib/components/ui/tabs";
  import { auth, isTauriRuntime, refreshSession } from "$lib/auth.svelte";
  import { getDemoPosts } from "$lib/demo";
  import { t } from "$lib/i18n.svelte";
  import { layout } from "$lib/layout.svelte";
  import type { TimelinePost } from "$lib/post";
  import {
    clearTimeline,
    loadTimeline,
    refreshTimeline,
    restartTimelineStream,
    startTimelineStream,
    stopTimelineStream,
    timelineFor,
    type FeedKind,
  } from "$lib/timeline.svelte";

  let activeTab = $state<FeedKind>("following");

  const preview = !isTauriRuntime();
  const demoPosts = $derived(preview ? getDemoPosts() : []);
  const followingTimeline = timelineFor("following");
  const discoverTimeline = timelineFor("discover");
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

  const deckFeedState = $derived.by((): FeedState => {
    if (preview) return "preview";
    if (isAuthBusy()) return "loading";
    if (auth.status !== "ready") return "signed-out";
    const states = [followingTimeline, discoverTimeline];
    if (states.some((state) => state.status === "ready")) return "ready";
    if (states.every((state) => state.status === "error")) return "error";
    if (states.every((state) => state.status === "ready")) return "empty";
    return "loading";
  });

  const errorDetail = $derived(activeTimeline.error?.detail ?? "");
  const deckErrorDetail = $derived(
    followingTimeline.error?.detail ?? discoverTimeline.error?.detail ?? "",
  );

  const followingPosts = $derived(preview ? demoPosts : followingTimeline.posts);
  const discoverPosts = $derived(preview ? demoPosts : discoverTimeline.posts);
  const bookmarks = $derived.by((): TimelinePost[] => {
    const byId = new Map<string, TimelinePost>();
    for (const post of [...followingPosts, ...discoverPosts]) {
      if (post.bookmarked) byId.set(post.id, post);
    }
    return [...byId.values()];
  });

  function loadAllFeeds(): void {
    void loadTimeline("following");
    void loadTimeline("discover");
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
      untrack(clearTimeline);
    }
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
      if (document.visibilityState === "visible") {
        void refreshTimeline("following");
        void refreshTimeline("discover");
      }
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
  <Sidebar />

  {#if layout.mode === "deck"}
    <main class="flex min-w-0 flex-1">
      {#if deckFeedState === "preview" || deckFeedState === "ready"}
        <DeckView
          {followingPosts}
          {discoverPosts}
          {bookmarks}
          {preview}
        />
      {:else if deckFeedState === "loading"}
        <TimelineState loading message={t("timeline.loading")} />
      {:else if deckFeedState === "error"}
        <TimelineState
          message={t("timeline.error", { detail: deckErrorDetail })}
          onRetry={loadAllFeeds}
        />
      {:else if deckFeedState === "signed-out"}
        <TimelineState message={t("timeline.signedOut")} />
      {:else}
        <TimelineState message={t("timeline.empty")} />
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
