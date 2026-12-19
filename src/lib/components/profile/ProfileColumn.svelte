<script lang="ts">
  import { untrack } from "svelte";
  import CalendarDays from "@lucide/svelte/icons/calendar-days";
  import BellPlus from "@lucide/svelte/icons/bell-plus";
  import BellRing from "@lucide/svelte/icons/bell-ring";
  import { Spinner } from "$lib/components/ui/spinner";
  import Mail from "@lucide/svelte/icons/mail";
  import Tag from "@lucide/svelte/icons/tag";
  import UserCheck from "@lucide/svelte/icons/user-check";
  import UserPlus from "@lucide/svelte/icons/user-plus";
  import { openUrl } from "$lib/api/opener";
  import DeckColumnHeader from "../deck/DeckColumnHeader.svelte";
  import { isRendered } from "$lib/domain/visibility";
  import ProfileExtrasList from "./ProfileExtrasList.svelte";
  import ProfileTabs from "./ProfileTabs.svelte";
  import SubscribeProfileDialog from "./SubscribeProfileDialog.svelte";
  import UnfollowConfirmDialog from "./UnfollowConfirmDialog.svelte";
  import VerifiedBadge from "./VerifiedBadge.svelte";
  import LazyPostCard from "../post/LazyPostCard.svelte";
  import StandardSiteLogo from "../brand/StandardSiteLogo.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { Button } from "$lib/components/ui/button";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { chatState, openConvoWithMember } from "$lib/state/chat.svelte";
  import { errorText } from "$lib/state/errorText";
  import { layout } from "$lib/state/layout.svelte";
  import { columnWidth, type DeckProfileColumn } from "$lib/domain/deckModel";
  import { openFollowList } from "$lib/state/followList.svelte";
  import { openKnownFollowers } from "$lib/state/knownFollowers.svelte";
  import { i18n, t } from "$lib/state/i18n.svelte";
  import { nav, openMessagesView } from "$lib/state/navigation.svelte";
  import {
    loadMoreProfileColumn,
    loadProfileColumn,
    profileColumnState,
    retryProfileColumnTab,
    setProfileColumnTab,
    toggleFollowColumn,
    updateActivitySubscriptionColumn,
  } from "$lib/state/profile.svelte";
  import { cn } from "$lib/domain/utils";
  import { accountScrollKey, scrollMemory } from "$lib/domain/scrollMemory";

  let {
    column,
    index,
    preview = false,
  }: { column: DeckProfileColumn; index: number; preview?: boolean } = $props();

  const profileSlot = $derived(profileColumnState(column.id));
  const profile = $derived(profileSlot.profile);
  const displayName = $derived(
    profile?.displayName?.trim() || profile?.handle || "",
  );
  const hasDisplayName = $derived(Boolean(profile?.displayName?.trim()));
  const isFollowing = $derived(Boolean(profile?.following));
  const initial = $derived([...displayName][0]?.toUpperCase() || "U");
  const knownFollowers = $derived(profile?.knownFollowers ?? null);
  const knownFollowerPreview = $derived(
    knownFollowers && knownFollowers.followers.length > 0
      ? knownFollowers.followers.slice(0, 3)
      : [],
  );
  const knownFollowersLabel = $derived.by(() => {
    const first = knownFollowerPreview[0];
    if (!first) return "";
    const name = first.displayName?.trim() || first.handle;
    const others = knownFollowers ? knownFollowers.count - 1 : 0;
    if (others > 0) {
      return t("profile.followedByOthers", { name, count: others });
    }
    return t("profile.followedBy", { name });
  });
  const title = $derived(displayName || t("profile.title"));
  const width = $derived(columnWidth(column));
  const scrollKey = $derived(
    accountScrollKey(auth.account?.did, `column:${column.id}`),
  );
  const joinedDate = $derived.by(() => {
    const value = profileSlot.profile?.createdAt;
    if (!value) return "";
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) return "";
    return new Intl.DateTimeFormat(i18n.locale, {
      year: "numeric",
      month: "long",
    }).format(date);
  });

  let startingConvo = $state(false);
  let messageError = $state("");
  let activityDialogOpen = $state(false);
  let unfollowOpen = $state(false);
  let sentinel = $state<HTMLDivElement | null>(null);
  const subscriptionsAllowed = $derived.by(() => {
    const current = profileSlot.profile;
    if (!current || auth.account?.did === current.did) return false;
    switch (current.allowActivitySubscriptions) {
      case "mutuals":
        return Boolean(current.following && current.followedBy);
      case "none":
        return false;
      case "followers":
      case undefined:
      case null:
      default:
        return Boolean(current.following);
    }
  });
  const hasActivitySubscription = $derived(
    Boolean(
      profileSlot.profile?.activitySubscription?.post ||
        profileSlot.profile?.activitySubscription?.reply,
    ),
  );

  $effect(() => {
    const actor = column.target;
    const status = auth.status;
    void auth.selection;
    if (preview || !isTauriRuntime() || status !== "ready" || !actor) return;
    untrack(() => void loadProfileColumn(column.id, actor));
  });

  $effect(() => {
    const target = sentinel;
    const columnId = column.id;
    if (
      !target ||
      profileSlot.status !== "ready" ||
      !profileSlot.cursor ||
      profileSlot.loadingMore ||
      profileSlot.loadMoreError
    ) {
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (
          entries.some((entry) => entry.isIntersecting) &&
          isRendered(target)
        ) {
          void loadMoreProfileColumn(columnId);
        }
      },
      { rootMargin: "400px 0px" },
    );
    observer.observe(target);
    return () => observer.disconnect();
  });

  async function openMessage() {
    const current = profileSlot.profile;
    if (!current || startingConvo) return;
    startingConvo = true;
    messageError = "";
    const ok = await openConvoWithMember(current.did);
    startingConvo = false;
    if (ok) {
      openMessagesView();
    } else {
      messageError = errorText("messages.startError", chatState.error);
    }
  }

  function refresh() {
    if (preview) return;
    void loadProfileColumn(column.id, column.target, true);
  }

  async function openExternalLink(event: MouseEvent, uri: string) {
    event.preventDefault();
    if (isTauriRuntime()) {
      try {
        await openUrl(uri);
        return;
      } catch {
        // Fall through to window.open for preview/web contexts.
      }
    }
    window.open(uri, "_blank", "noopener,noreferrer");
  }

  function count(value: number): string {
    return value.toLocaleString(i18n.locale);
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
    count={profile ? count(profile.posts) : null}
    {preview}
    refresh={refresh}
    refreshing={profileSlot.status === "loading"}
  />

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
    {:else if profileSlot.status === "idle" || profileSlot.status === "loading"}
      <TimelineState loading message={t("profile.loading")} />
    {:else if profileSlot.status === "error"}
      <TimelineState
        message={t("profile.error", {
          detail: profileSlot.error?.detail ?? "",
        })}
        onRetry={() => void loadProfileColumn(column.id, column.target, true)}
      />
    {:else if profile}
      <div class="border-b border-line">
        {#if profile.banner}
          <div class="aspect-[740/247] w-full overflow-hidden bg-panel-2">
            <img
              src={profile.banner}
              alt=""
              loading="lazy"
              class="size-full object-cover"
            />
          </div>
        {/if}
        <div class="px-4 pb-4 pt-3">
          <div class="flex items-start gap-3">
            {#if profile.avatar}
              <img
                src={profile.avatar}
                alt=""
                loading="lazy"
                class="size-14 shrink-0 rounded-full border-2 border-canvas bg-panel-2 object-cover"
              />
            {:else}
              <span
                class="grid size-14 shrink-0 place-items-center rounded-full border-2 border-canvas bg-brand-soft text-base font-medium text-brand"
              >
                {initial}
              </span>
            {/if}
            <div class="min-w-0 flex-1 pt-0.5">
              <h2 class="flex min-w-0 items-center gap-1 text-sm font-semibold">
                <span class="truncate">{displayName}</span>
                {#if profile.verified}
                  <VerifiedBadge />
                {/if}
              </h2>
              {#if hasDisplayName}
                <p class="truncate text-xs text-ink-faint">
                  @{profile.handle}
                </p>
              {/if}
            </div>
          </div>

          {#if auth.account?.did !== profile.did}
            <div class="mt-3 flex flex-col gap-1.5">
              <div class="flex items-center gap-2">
                <Button
                  variant={isFollowing ? "outline" : "default"}
                  size="sm"
                  disabled={profileSlot.pendingFollow ||
                    !isTauriRuntime() ||
                    auth.status !== "ready"}
                  aria-pressed={isFollowing}
                  onclick={() => {
                    if (isFollowing) {
                      unfollowOpen = true;
                    } else {
                      void toggleFollowColumn(column.id);
                    }
                  }}
                  class={cn(
                    "h-8 flex-1 gap-1.5 rounded-lg px-3 text-xs font-medium",
                    isFollowing &&
                      "border-line bg-transparent text-ink hover:bg-panel-2",
                  )}
                >
                  {#if profileSlot.pendingFollow}
                    <Spinner data-icon="inline-start" class="animate-spin" />
                  {:else if isFollowing}
                    <UserCheck data-icon="inline-start" />
                  {:else}
                    <UserPlus data-icon="inline-start" />
                  {/if}
                  {isFollowing ? t("profile.following") : t("profile.follow")}
                </Button>
                <Button
                  variant="outline"
                  size="sm"
                  disabled={startingConvo ||
                    !isTauriRuntime() ||
                    auth.status !== "ready"}
                  onclick={() => void openMessage()}
                  class="h-8 gap-1.5 rounded-lg border-line bg-transparent px-3 text-xs font-medium text-ink hover:bg-panel-2"
                >
                  {#if startingConvo}
                    <Spinner data-icon="inline-start" class="animate-spin" />
                  {:else}
                    <Mail data-icon="inline-start" />
                  {/if}
                  {t("profile.message")}
                </Button>
                {#if subscriptionsAllowed}
                  <Button
                    variant="outline"
                    size="icon-sm"
                    aria-label={t("profile.activityButton")}
                    title={t("profile.activityButton")}
                    aria-pressed={hasActivitySubscription}
                    onclick={() => (activityDialogOpen = true)}
                    class={cn(
                      "size-8 shrink-0 rounded-lg border-line bg-transparent text-ink-muted hover:bg-panel-2 hover:text-ink",
                      hasActivitySubscription && "text-brand",
                    )}
                  >
                    {#if hasActivitySubscription}
                      <BellRing />
                    {:else}
                      <BellPlus />
                    {/if}
                  </Button>
                {/if}
              </div>
              {#if profileSlot.followError}
                <p class="text-xs leading-relaxed text-danger">
                  {t("profile.actionError", {
                    detail: profileSlot.followError.detail ?? "",
                  })}
                </p>
              {/if}
              {#if messageError}
                <p class="text-xs leading-relaxed text-danger">
                  {messageError}
                </p>
              {/if}
            </div>
          {/if}

          {#if profile.description}
            <p
              class="mt-3 line-clamp-4 whitespace-pre-wrap break-words text-sm leading-relaxed text-ink-muted"
            >
              {profile.description}
            </p>
          {/if}
          {#if profile.links && profile.links.length > 0}
            <div class="mt-2 flex flex-wrap gap-1.5">
              {#each profile.links as link (link.uri)}
                <button
                  type="button"
                  onclick={(event) => void openExternalLink(event, link.url)}
                  title={link.url}
                  class="inline-flex max-w-full items-center gap-1.5 rounded-full border border-line bg-panel-2 px-2 py-0.5 text-xs text-ink transition-colors hover:border-line-strong hover:text-brand"
                >
                  {#if link.icon}
                    <img
                      src={link.icon}
                      alt=""
                      loading="lazy"
                      decoding="async"
                      class="size-3 shrink-0 rounded-sm object-contain"
                    />
                  {/if}
                  <span class="truncate">
                    {link.title?.trim() || link.url}
                  </span>
                </button>
              {/each}
            </div>
          {/if}

          {#if joinedDate || profile.pronouns}
            <div
              class="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-ink-faint"
            >
              {#if joinedDate}
                <span class="inline-flex items-center gap-1.5">
                  <CalendarDays />
                  {t("profile.joined", { date: joinedDate })}
                </span>
              {/if}
              {#if profile.pronouns}
                <span class="inline-flex items-center gap-1.5">
                  <Tag />
                  {profile.pronouns}
                </span>
              {/if}
            </div>
          {/if}

          {#if knownFollowerPreview.length > 0}
            <button
              type="button"
              onclick={() => void openKnownFollowers(profile.did)}
              class="mt-2 flex max-w-full items-center gap-1.5 text-left text-xs text-ink-muted hover:underline"
            >
              <span class="flex shrink-0 items-center gap-0.5">
                {#each knownFollowerPreview as follower (follower.did)}
                  {#if follower.avatar}
                    <img
                      src={follower.avatar}
                      alt=""
                      loading="lazy"
                      class="size-4 rounded-full border border-canvas bg-panel-2 object-cover"
                    />
                  {:else}
                    <span
                      class="grid size-4 place-items-center rounded-full border border-canvas bg-brand-soft text-[9px] font-medium text-brand"
                    >
                      {[
                        ...(follower.displayName?.trim() || follower.handle),
                      ][0]?.toUpperCase() || "U"}
                    </span>
                  {/if}
                {/each}
              </span>
              <span class="truncate">{knownFollowersLabel}</span>
            </button>
          {/if}

          <div
            class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-1 border-t border-line pt-3 text-xs"
          >
            <p class="flex items-baseline gap-1">
              <span class="font-medium tabular-nums text-ink">
                {count(profile.posts)}
              </span>
              <span class="text-ink-muted">{t("profile.posts")}</span>
            </p>
            <button
              type="button"
              onclick={() => void openFollowList(profile.did, "follows")}
              class="flex cursor-pointer items-baseline gap-1 hover:underline"
            >
              <span class="font-medium tabular-nums text-ink">
                {count(profile.follows)}
              </span>
              <span class="text-ink-muted">{t("profile.follows")}</span>
            </button>
            <button
              type="button"
              onclick={() => void openFollowList(profile.did, "followers")}
              class="flex cursor-pointer items-baseline gap-1 hover:underline"
            >
              <span class="font-medium tabular-nums text-ink">
                {count(profile.followers)}
              </span>
              <span class="text-ink-muted">{t("profile.followers")}</span>
            </button>
          </div>
        </div>
      </div>

      {#if profileSlot.standardSite.length > 0}
        <div class="border-b border-line px-4 py-3">
          <div class="mb-1.5 flex items-center gap-1.5 text-xs text-ink-muted">
            <StandardSiteLogo class="size-4 text-brand" />
            <span class="font-medium text-ink">{t("profile.standardSite")}</span>
          </div>
          <div class="flex flex-col gap-1">
            {#each profileSlot.standardSite.slice(0, 2) as article (article.uri)}
              <a
                href={article.url}
                onclick={(event) => void openExternalLink(event, article.url)}
                class="block truncate text-xs text-ink hover:underline"
              >
                {article.title}
              </a>
            {/each}
          </div>
        </div>
      {/if}

      <ProfileTabs
        compact
        tab={profileSlot.tab}
        onSelect={(tab) => void setProfileColumnTab(column.id, tab)}
      />

      {#if profileSlot.tab === "feeds" ||
        profileSlot.tab === "lists" ||
        profileSlot.tab === "starterPacks"}
        {#if profileSlot.tabStatus === "loading"}
          <div
            class="flex items-center justify-center gap-2 px-4 py-8 text-xs text-ink-faint"
          >
            <Spinner class="size-4 animate-spin" />
            {t("timeline.loading")}
          </div>
        {:else if profileSlot.tabStatus === "error"}
          <div class="flex flex-col items-center gap-2 px-4 py-8">
            <p class="text-xs leading-relaxed text-ink-faint">
              {t("profile.error", {
                detail: profileSlot.tabError?.detail ?? "",
              })}
            </p>
            <Button
              variant="outline"
              size="sm"
              class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
              onclick={() => void retryProfileColumnTab(column.id)}
            >
              {t("timeline.retry")}
            </Button>
          </div>
        {:else}
          <ProfileExtrasList
            compact
            tab={profileSlot.tab}
            feeds={profileSlot.feeds}
            lists={profileSlot.lists}
            starterPacks={profileSlot.starterPacks}
          />
        {/if}
      {:else if profileSlot.tabStatus === "loading"}
        <div
          class="flex items-center justify-center gap-2 px-4 py-8 text-xs text-ink-faint"
        >
          <Spinner class="size-4 animate-spin" />
          {t("timeline.loading")}
        </div>
      {:else if profileSlot.tabStatus === "error"}
        <div class="flex flex-col items-center gap-2 px-4 py-8">
          <p class="text-xs leading-relaxed text-ink-faint">
            {t("profile.error", {
              detail: profileSlot.tabError?.detail ?? "",
            })}
          </p>
          <Button
            variant="outline"
            size="sm"
            class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
            onclick={() => void retryProfileColumnTab(column.id)}
          >
            {t("timeline.retry")}
          </Button>
        </div>
      {:else if profileSlot.posts.length === 0}
        <p class="px-4 py-8 text-sm text-ink-faint">
          {t(`profile.emptyTab.${profileSlot.tab}`)}
        </p>
      {:else}
        <div>
          {#each profileSlot.posts as post, index (post.id)}
            <LazyPostCard
              {post}
              compact
              eager={index < 6}
              active={nav.view.kind === "home" && layout.mode === "deck"}
            />
          {/each}
        </div>
        {#if profileSlot.tabStatus === "ready" &&
          (profileSlot.loadingMore ||
            profileSlot.loadMoreError ||
            profileSlot.cursor)}
          <div class="flex flex-col items-center gap-2 px-4 py-4">
            <div bind:this={sentinel} class="h-px w-full" aria-hidden="true"></div>
            {#if profileSlot.loadingMore}
              <span class="flex items-center gap-2 text-xs text-ink-faint">
                <Spinner class="animate-spin" />
                {t("timeline.loadingMore")}
              </span>
            {:else if profileSlot.loadMoreError}
              <p class="text-xs text-ink-faint">
                {t("profile.error", {
                  detail: profileSlot.loadMoreError.detail ?? "",
                })}
              </p>
              <Button
                variant="outline"
                size="sm"
                class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                onclick={() => void loadMoreProfileColumn(column.id)}
              >
                {t("timeline.retry")}
              </Button>
            {/if}
          </div>
        {/if}
      {/if}
    {:else}
      <TimelineState message={t("profile.empty")} />
    {/if}
  </div>
  <SubscribeProfileDialog
    bind:open={activityDialogOpen}
    profile={profileSlot.profile}
    saving={profileSlot.activityPending}
    error={profileSlot.activityError}
    onSave={(post, reply) =>
      updateActivitySubscriptionColumn(column.id, post, reply)}
  />
  <UnfollowConfirmDialog
    bind:open={unfollowOpen}
    handle={profileSlot.profile?.handle ?? ""}
    pending={profileSlot.pendingFollow}
    onConfirm={() => void toggleFollowColumn(column.id)}
  />
</div>
