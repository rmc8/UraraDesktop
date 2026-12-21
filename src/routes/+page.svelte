<script lang="ts">
  import { tick, untrack } from "svelte";
  import ArrowUp from "@lucide/svelte/icons/arrow-up";
  import Pen from "@lucide/svelte/icons/pen";
  import X from "@lucide/svelte/icons/x";
  import CommandPalette from "$lib/components/app/CommandPalette.svelte";
  import ComposerDialog from "$lib/components/compose/ComposerDialog.svelte";
  import DeckAddColumnDialog from "$lib/components/deck/DeckAddColumnDialog.svelte";
  import DeckColumnSettingsDialog from "$lib/components/deck/DeckColumnSettingsDialog.svelte";
  import DeckManageDialog from "$lib/components/deck/DeckManageDialog.svelte";
  import TimelineStreamDialog from "$lib/components/deck/TimelineStreamDialog.svelte";
  import DeckView from "$lib/components/deck/DeckView.svelte";
  import DeckWindow from "$lib/components/deck/DeckWindow.svelte";
  import FollowListDialog from "$lib/components/profile/FollowListDialog.svelte";
  import KnownFollowersDialog from "$lib/components/profile/KnownFollowersDialog.svelte";
  import MessagesView from "$lib/components/messages/MessagesView.svelte";
  import NotificationsView from "$lib/components/notifications/NotificationsView.svelte";
  import LazyPostCard from "$lib/components/post/LazyPostCard.svelte";
  import QuickFilterBar from "$lib/components/feed/QuickFilterBar.svelte";
  import PostReactionsDialog from "$lib/components/post/PostReactionsDialog.svelte";
  import EditPostDialog from "$lib/components/post/EditPostDialog.svelte";
  import PostEditHistoryDialog from "$lib/components/post/PostEditHistoryDialog.svelte";
  import PostGatesDialog from "$lib/components/post/PostGatesDialog.svelte";
  import SingleFeedView from "$lib/components/feed/SingleFeedView.svelte";
  import ProfileView from "$lib/components/profile/ProfileView.svelte";
  import StarterPackView from "$lib/components/profile/StarterPackView.svelte";
  import RightRail from "$lib/components/app/RightRail.svelte";
  import SearchView from "$lib/components/search/SearchView.svelte";
  import ExploreView from "$lib/components/search/ExploreView.svelte";
  import ExplorerView from "$lib/components/explorer/ExplorerView.svelte";
  import TopicView from "$lib/components/search/TopicView.svelte";
  import AtmosphereView from "$lib/components/search/AtmosphereView.svelte";
  import ShortcutsDialog from "$lib/components/app/ShortcutsDialog.svelte";
  import OnboardingDialog from "$lib/components/app/OnboardingDialog.svelte";
  import SupportDialog from "$lib/components/app/SupportDialog.svelte";
  import BskyStatusBanner from "$lib/components/app/BskyStatusBanner.svelte";
  import CreateStarterPackDialog from "$lib/components/profile/CreateStarterPackDialog.svelte";
  import LocalFeedBuilderDialog from "$lib/components/feed/LocalFeedBuilderDialog.svelte";
  import Sidebar from "$lib/components/app/Sidebar.svelte";
  import ThreadDetailView from "$lib/components/thread/ThreadDetailView.svelte";
  import TimelineLoadMore from "$lib/components/post/TimelineLoadMore.svelte";
  import TimelineState from "$lib/components/post/TimelineState.svelte";
  import * as Tabs from "$lib/components/ui/tabs";
  import { Button } from "$lib/components/ui/button";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { openComposer } from "$lib/state/compose.svelte";
  import { deckAddUi } from "$lib/state/deckUi.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { layout } from "$lib/state/layout.svelte";
  import { nav } from "$lib/state/navigation.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/domain/scrollMemory";
  import { singleView } from "$lib/state/singleView.svelte";
  import { initTimelineLifecycle } from "$lib/state/timelineLifecycle.svelte";
  import { type FeedKind } from "$lib/domain/timelineFeed";
import { applyPendingTimeline, loadTimeline, timelineFor } from "$lib/state/timeline.svelte";
  import { passesQuickFilters } from "$lib/domain/quickFilter";
  import { filterModeratedPosts } from "$lib/domain/postFilter";
  import { filterUnfollowedReplies } from "$lib/domain/replyFilter";
  import { moderationUi } from "$lib/state/moderation.svelte";
  import { quickFilterState } from "$lib/state/quickFilter.svelte";
  import { settingsState } from "$lib/state/settings.svelte";
  import { localPrefs, setLocalPref } from "$lib/state/localPrefs.svelte";

  const activeTab = $derived(singleView.feed);

  const preview = !isTauriRuntime();
  const posts = $derived(timelineFor(activeTab).posts);
  const viewerDid = $derived(auth.account?.did ?? null);
  const hideUnfollowedReplies = $derived(
    settingsState.display?.feedView.hideRepliesByUnfollowed ?? true,
  );
  const visiblePosts = $derived(
    filterModeratedPosts(
      filterUnfollowedReplies(
        posts.filter((post) =>
          passesQuickFilters(post, quickFilterState.active),
        ),
        viewerDid,
        hideUnfollowedReplies,
      ),
      moderationUi.mutes,
      moderationUi.blocks,
    ),
  );
  const pendingCount = $derived(timelineFor(activeTab).pending.length);
  const timelineScrollKey = $derived(
    accountScrollKey(auth.account?.did, `feed:${activeTab}`),
  );
  let feedScroller = $state<HTMLDivElement | null>(null);

  $effect(() => {
    const pending = preview ? 0 : timelineFor(activeTab).pending.length;
    const target = feedScroller;
    const tab = activeTab;
    if (pending === 0 || !target || target.scrollTop > 8) return;
    untrack(() => {
      applyPendingTimeline(tab);
      target.scrollTop = 0;
    });
  });

  async function revealPending() {
    if (preview) return;
    applyPendingTimeline(activeTab);
    await tick();
    feedScroller?.scrollTo({ top: 0, behavior: "smooth" });
  }

  initTimelineLifecycle(preview);

  // Keep visited home layouts mounted so switching layouts or returning from
  // another page only toggles visibility instead of remounting post cards.
  let homeVisited = $state(nav.view.kind === "home");
  let singleVisited = $state(layout.mode === "single");
  let deckVisited = $state(layout.mode === "deck");

  $effect(() => {
    if (nav.view.kind === "home") homeVisited = true;
  });

  $effect(() => {
    if (layout.mode === "deck") deckVisited = true;
    else singleVisited = true;
  });

  $effect(() => {
    if (preview) return;
    const status = auth.status;
    const tab = activeTab;
    if (status !== "ready" || !auth.account) return;
    if (timelineFor(tab).status === "idle") {
      untrack(() => void loadTimeline(tab));
    }
  });

  type FeedState =
    | "loading"
    | "signed-out"
    | "error"
    | "empty"
    | "ready";

  const feedState = $derived.by((): FeedState => {
    if (isAuthInProgress()) return "loading";
    if (auth.status !== "ready") return "signed-out";
    const status = timelineFor(activeTab).status;
    if (status === "error") return "error";
    if (
      status === "ready" ||
      (status === "loading" && timelineFor(activeTab).posts.length > 0)
    ) {
      return timelineFor(activeTab).posts.length === 0 ? "empty" : "ready";
    }
    return "loading";
  });

  const errorDetail = $derived(timelineFor(activeTab).error?.detail ?? "");
</script>

<div class="flex h-dvh overflow-hidden">
  {#if !localPrefs.zenMode}
    <Sidebar onCompose={openComposer} />
  {/if}

  {#if localPrefs.zenMode}
    <button
      type="button"
      onclick={() => setLocalPref("zenMode", false)}
      aria-label={t("zen.exit")}
      title={t("zen.exit")}
      class="fixed right-4 top-4 z-40 flex h-8 items-center gap-1.5 rounded-lg border border-line bg-panel px-3 text-xs text-ink-muted transition-colors hover:bg-panel-2 hover:text-ink"
    >
      <X />
      {t("zen.exit")}
    </button>
  {/if}

  <div class="relative flex min-w-0 flex-1">
    {#if homeVisited}
      <div
        class={nav.view.kind === "home"
          ? "visible relative flex min-w-0 flex-1"
          : "pointer-events-none invisible absolute inset-0 flex min-w-0"}
      >
      {#if singleVisited || layout.mode === "single"}
        <main
          class={nav.view.kind === "home" && layout.mode === "single"
            ? "visible absolute inset-0 flex min-w-0"
            : "pointer-events-none invisible absolute inset-0 flex min-w-0"}
        >
      <section class="flex min-w-0 flex-1 flex-col border-line lg:border-r">
        <div
          class="flex shrink-0 items-center border-b border-line bg-canvas"
        >
          <div class="mx-auto w-full max-w-content px-6">
            <Tabs.Root
              value={activeTab}
              onValueChange={(value) => (singleView.feed = value as FeedKind)}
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

        {#if localPrefs.showQuickFilterBar || quickFilterState.active.length > 0}
          <QuickFilterBar />
        {/if}

        <div
          bind:this={feedScroller}
          {@attach scrollMemory(timelineScrollKey)}
          class="flex-1 overflow-y-auto"
        >
          {#if pendingCount > 0}
            <div class="pointer-events-none sticky top-2 z-10 flex h-0 justify-center">
              <button
                type="button"
                onclick={revealPending}
                class="pointer-events-auto inline-flex h-8 items-center gap-1.5 rounded-lg border border-line bg-panel px-3 text-xs font-medium text-ink transition-colors hover:bg-panel-2"
              >
                <ArrowUp class="size-3.5" aria-hidden="true" />
                {t("timeline.newPosts", { count: pendingCount })}
              </button>
            </div>
          {/if}
          <div class="mx-auto w-full max-w-content">
            {#if auth.status === "ready" && auth.account}
              <div class="border-b border-line px-6 py-2">
                <Button
                  size="sm"
                  onclick={() => openComposer()}
                  aria-label={t("compose.title")}
                  class="h-8 w-full gap-1.5 rounded-lg px-3 text-xs"
                >
                  <Pen class="size-3.5" aria-hidden="true" />
                  {t("sidebar.compose")}
                </Button>
              </div>
            {/if}

            {#if feedState === "ready"}
              {#if visiblePosts.length === 0 && posts.length > 0}
                <TimelineState message={t("timeline.filteredEmpty")} />
              {:else}
                <div>
                  {#each visiblePosts as post, index (post.id)}
                    <LazyPostCard
                      {post}
                      eager={index < 8}
                      active={nav.view.kind === "home" && layout.mode === "single"}
                    />
                  {/each}
                </div>
              {/if}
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

      {#if !localPrefs.zenMode}
        <RightRail />
      {/if}
        </main>
      {/if}

      {#if deckVisited || layout.mode === "deck"}
        <main
          class={nav.view.kind === "home" && layout.mode === "deck"
            ? "visible absolute inset-0 flex min-w-0"
            : "pointer-events-none invisible absolute inset-0 flex min-w-0"}
        >
          {#if preview || auth.status === "ready"}
            <DeckView {preview} />
          {:else if isAuthInProgress()}
            <TimelineState loading message={t("timeline.loading")} />
          {:else}
            <TimelineState message={t("timeline.signedOut")} />
          {/if}
        </main>
      {/if}
      </div>
    {/if}

    {#if nav.view.kind === "notifications"}
      <NotificationsView />
    {:else if nav.view.kind === "messages"}
      <MessagesView />
    {:else if nav.view.kind === "search"}
      <SearchView />
    {:else if nav.view.kind === "explore"}
      <ExploreView />
    {:else if nav.view.kind === "explorer"}
      <ExplorerView />
    {:else if nav.view.kind === "topic"}
      <TopicView topic={nav.view.topic} />
    {:else if nav.view.kind === "atmosphere"}
      <AtmosphereView />
    {:else if nav.view.kind === "profile"}
      <ProfileView actor={nav.view.actor} />
    {:else if nav.view.kind === "thread"}
      <ThreadDetailView uri={nav.view.uri} />
    {:else if nav.view.kind === "feed"}
      <SingleFeedView feed={nav.view.feed} title={nav.view.title} />
    {:else if nav.view.kind === "starterPack"}
      <StarterPackView uri={nav.view.uri} />
    {/if}
  </div>
</div>

<BskyStatusBanner />

<ComposerDialog />

<DeckAddColumnDialog bind:open={deckAddUi.open} />

<DeckManageDialog />

<DeckColumnSettingsDialog />

<DeckWindow />

<TimelineStreamDialog />

<FollowListDialog />

<KnownFollowersDialog />

<ShortcutsDialog />

<OnboardingDialog />

<SupportDialog />

<CreateStarterPackDialog />

<LocalFeedBuilderDialog />

<CommandPalette />

<PostReactionsDialog />
<EditPostDialog />
<PostEditHistoryDialog />
<PostGatesDialog />
