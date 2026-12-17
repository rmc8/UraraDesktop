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
  import { auth, isTauriRuntime } from "$lib/auth.svelte";
  import { getDemoPosts } from "$lib/demo";
  import { t } from "$lib/i18n.svelte";
  import { layout } from "$lib/layout.svelte";
  import { clearTimeline, loadTimeline, timeline } from "$lib/timeline.svelte";

  let activeTab = $state<"following" | "discover">("following");

  const preview = !isTauriRuntime();
  const posts = $derived(preview ? getDemoPosts() : timeline.posts);

  type FeedState =
    | "preview"
    | "loading"
    | "signed-out"
    | "error"
    | "empty"
    | "ready";

  const feedState = $derived.by((): FeedState => {
    if (preview) return "preview";
    if (
      auth.status === "restoring" ||
      auth.status === "starting" ||
      auth.status === "waiting" ||
      auth.status === "exchanging"
    ) {
      return "loading";
    }
    if (auth.status !== "ready") return "signed-out";
    if (timeline.status === "error") return "error";
    if (timeline.status === "ready") {
      return timeline.posts.length === 0 ? "empty" : "ready";
    }
    return "loading";
  });

  const errorDetail = $derived(timeline.error?.detail ?? "");

  $effect(() => {
    if (preview) return;
    const status = auth.status;
    if (status === "ready") {
      untrack(() => {
        void loadTimeline();
      });
    } else if (
      status !== "restoring" &&
      status !== "starting" &&
      status !== "waiting" &&
      status !== "exchanging"
    ) {
      untrack(() => clearTimeline());
    }
  });
</script>

<div class="flex h-screen overflow-hidden">
  <Sidebar />

  {#if layout.mode === "deck"}
    <main class="flex min-w-0 flex-1">
      {#if feedState === "preview" || feedState === "ready"}
        <DeckView {posts} />
      {:else if feedState === "loading"}
        <TimelineState loading message={t("timeline.loading")} />
      {:else if feedState === "error"}
        <TimelineState
          message={t("timeline.error", { detail: errorDetail })}
          onRetry={() => void loadTimeline()}
        />
      {:else if feedState === "signed-out"}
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
              onValueChange={(value) =>
                (activeTab = value as "following" | "discover")}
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
              <TimelineLoadMore />
            {:else if feedState === "loading"}
              <TimelineState loading message={t("timeline.loading")} />
            {:else if feedState === "error"}
              <TimelineState
                message={t("timeline.error", { detail: errorDetail })}
                onRetry={() => void loadTimeline()}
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
