<script lang="ts">
  import { untrack } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import ArrowUpRight from "@lucide/svelte/icons/arrow-up-right";
  import Ban from "@lucide/svelte/icons/ban";
  import BellPlus from "@lucide/svelte/icons/bell-plus";
  import BellRing from "@lucide/svelte/icons/bell-ring";
  import CalendarDays from "@lucide/svelte/icons/calendar-days";
  import Flag from "@lucide/svelte/icons/flag";
  import Heart from "@lucide/svelte/icons/heart";
  import Image from "@lucide/svelte/icons/image";
  import Link from "@lucide/svelte/icons/link";
  import List from "@lucide/svelte/icons/list";
  import { Spinner } from "$lib/components/ui/spinner";
  import Mail from "@lucide/svelte/icons/mail";
  import MessageCircle from "@lucide/svelte/icons/message-circle";
  import MoreHorizontal from "@lucide/svelte/icons/more-horizontal";
  import Pencil from "@lucide/svelte/icons/pencil";
  import Plus from "@lucide/svelte/icons/plus";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Radio from "@lucide/svelte/icons/radio";
  import Repeat from "@lucide/svelte/icons/repeat";
  import Search from "@lucide/svelte/icons/search";
  import Tag from "@lucide/svelte/icons/tag";
  import User from "@lucide/svelte/icons/user";
  import UserCheck from "@lucide/svelte/icons/user-check";
  import UserPlus from "@lucide/svelte/icons/user-plus";
  import UserRound from "@lucide/svelte/icons/user-round";
  import Users from "@lucide/svelte/icons/users";
  import VolumeX from "@lucide/svelte/icons/volume-x";
  import X from "@lucide/svelte/icons/x";
  import { Input } from "$lib/components/ui/input";
  import ProfileCollectionDialog from "./ProfileCollectionDialog.svelte";
  import ProfileEditDialog from "./ProfileEditDialog.svelte";
  import ProfileExtrasList from "./ProfileExtrasList.svelte";
  import ProfileTabs from "./ProfileTabs.svelte";
  import SubscribeProfileDialog from "./SubscribeProfileDialog.svelte";
  import UnfollowConfirmDialog from "./UnfollowConfirmDialog.svelte";
  import VerifiedBadge from "./VerifiedBadge.svelte";
  import ReportDialog from "../moderation/ReportDialog.svelte";
  import LazyPostCard from "../post/LazyPostCard.svelte";
  import StandardSiteLogo from "../brand/StandardSiteLogo.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { openUrl } from "$lib/api/opener";
  import { copyToClipboard } from "$lib/domain/clipboard";
  import { Button } from "$lib/components/ui/button";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { openConvoWithMember } from "$lib/state/chat.svelte";
  import { type DeckTargetFeedKind } from "$lib/domain/deckModel";
import { ensureTargetColumn, openProfileColumn } from "$lib/state/deck.svelte";
  import { closeDeckWindow } from "$lib/state/deckWindow.svelte";
  import { toAppError } from "$lib/domain/errors";
  import { errorText } from "$lib/state/errorText";
  import { i18n, t } from "$lib/state/i18n.svelte";
  import { layout, setLayout } from "$lib/state/layout.svelte";
  import {
    focusDeckColumn,
    goBack,
    openMessagesView,
    selectView,
  } from "$lib/state/navigation.svelte";
  import { openFollowList } from "$lib/state/followList.svelte";
  import { openKnownFollowers } from "$lib/state/knownFollowers.svelte";
  import {
    blockActor,
    muteActor,
    unblockActor,
    unmuteActor,
  } from "$lib/state/moderation.svelte";
  import { hostOf } from "$lib/domain/post";
  import {
    clearProfileSearch,
    loadMoreProfile,
    loadMoreProfileSearch,
    loadProfile,
    profileState,
    retryProfileTab,
    runProfileSearch,
    setProfileTab,
    toggleFollow,
    updateActivitySubscription,
  } from "$lib/state/profile.svelte";
  import { chatState } from "$lib/state/chat.svelte";
  import { cn } from "$lib/domain/utils";

  let {
    actor,
    inWindow = false,
    onClose,
  }: {
    actor: string;
    inWindow?: boolean;
    onClose?: () => void;
  } = $props();
  let startingConvo = $state(false);
  let messageError = $state("");
  let editOpen = $state(false);
  let reportOpen = $state(false);
  let listDialogOpen = $state(false);
  let starterPackDialogOpen = $state(false);
  let moderationPending = $state(false);
  let moderationError = $state("");
  let profileSearchOpen = $state(false);
  let activityDialogOpen = $state(false);
  let unfollowOpen = $state(false);

  function closeProfileSearch() {
    profileSearchOpen = false;
    clearProfileSearch();
  }

  function toggleProfileSearch() {
    if (profileSearchOpen) {
      closeProfileSearch();
    } else {
      profileSearchOpen = true;
    }
  }

  async function copyProfileLink(): Promise<void> {
    const profile = profileState.profile;
    if (!profile) return;
    await copyToClipboard(`https://bsky.app/profile/${profile.handle}`);
  }

  async function toggleMute() {
    const profile = profileState.profile;
    if (!profile || moderationPending) return;
    moderationPending = true;
    moderationError = "";
    try {
      if (profile.muted) {
        await unmuteActor(profile.did);
      } else {
        await muteActor(profile.did);
      }
      if (profileState.profile?.did === profile.did) {
        profileState.profile = { ...profile, muted: !profile.muted };
      }
    } catch (error) {
      moderationError = t("profile.moderationError", {
        detail: toAppError(error, "moderation").detail ?? "",
      });
    } finally {
      moderationPending = false;
    }
  }

  async function toggleBlock() {
    const profile = profileState.profile;
    if (!profile || moderationPending) return;
    moderationPending = true;
    moderationError = "";
    try {
      if (profile.blocking) {
        await unblockActor(profile.blocking);
        if (profileState.profile?.did === profile.did) {
          profileState.profile = { ...profile, blocking: null };
        }
      } else {
        const blockUri = await blockActor(profile.did);
        if (profileState.profile?.did === profile.did) {
          profileState.profile = {
            ...profile,
            blocking: blockUri,
            followedBy: null,
          };
        }
      }
    } catch (error) {
      moderationError = t("profile.moderationError", {
        detail: toAppError(error, "moderation").detail ?? "",
      });
    } finally {
      moderationPending = false;
    }
  }

  async function openMessage() {
    const profile = profileState.profile;
    if (!profile || startingConvo) return;
    startingConvo = true;
    messageError = "";
    const ok = await openConvoWithMember(profile.did);
    startingConvo = false;
    if (ok) {
      openMessagesView();
    } else {
      messageError = errorText("messages.startError", chatState.error);
    }
  }

  function showColumn(id: string) {
    closeDeckWindow();
    if (layout.mode !== "deck") setLayout("deck");
    selectView({ kind: "home" });
    focusDeckColumn(id);
  }

  function handleBack() {
    if (inWindow && onClose) onClose();
    else goBack();
  }

  function addProfileToDeck() {
    const id = openProfileColumn(profileState.profile?.did || actor);
    if (id) showColumn(id);
  }

  function openActorColumn(kind: DeckTargetFeedKind, labelKey: string) {
    const profile = profileState.profile;
    if (!profile) return;
    const target = profile.handle || profile.did;
    const id = ensureTargetColumn(
      kind,
      target,
      `${t(labelKey)} (${target})`,
    );
    if (id) showColumn(id);
  }

  function openActorProfileColumn() {
    const profile = profileState.profile;
    if (!profile) return;
    const id = openProfileColumn(profile.did);
    if (id) showColumn(id);
  }

  const displayName = $derived(
    profileState.profile?.displayName?.trim() ||
      profileState.profile?.handle ||
      "",
  );
  const hasDisplayName = $derived(
    Boolean(profileState.profile?.displayName?.trim()),
  );
  const isFollowing = $derived(Boolean(profileState.profile?.following));
  const isMuted = $derived(Boolean(profileState.profile?.muted));
  const isBlocked = $derived(Boolean(profileState.profile?.blocking));
  const subscriptionsAllowed = $derived.by(() => {
    const current = profileState.profile;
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
      profileState.profile?.activitySubscription?.post ||
        profileState.profile?.activitySubscription?.reply,
    ),
  );
  const knownFollowers = $derived(profileState.profile?.knownFollowers ?? null);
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
  const initial = $derived([...displayName][0]?.toUpperCase() || "U");
  const joinedDate = $derived.by(() => {
    const value = profileState.profile?.createdAt;
    if (!value) return "";
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) return "";
    return new Intl.DateTimeFormat(i18n.locale, {
      year: "numeric",
      month: "long",
    }).format(date);
  });

  function count(value: number): string {
    return value.toLocaleString(i18n.locale);
  }

  function formatPublished(value: string): string {
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) return "";
    return new Intl.DateTimeFormat(i18n.locale, {
      year: "numeric",
      month: "short",
    }).format(date);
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

  $effect(() => {
    const current = actor;
    const status = auth.status;
    // Track the loaded actor and state so the reset on account switch reloads.
    const loadedActor = profileState.actor;
    const profileStatus = profileState.status;
    void auth.selection;
    if (!isTauriRuntime() || status !== "ready") return;
    if (loadedActor === current && profileStatus !== "idle") return;
    untrack(() => void loadProfile(current));
  });

  $effect(() => {
    // Close the profile-scoped search when navigating to a different profile.
    void actor;
    untrack(() => {
      profileSearchOpen = false;
      clearProfileSearch();
    });
  });

  let sentinel = $state<HTMLDivElement | null>(null);

  $effect(() => {
    const target = sentinel;
    const searching = profileState.searchSubmitted.length > 0;
    if (!target) return;
    if (searching) {
      if (
        profileState.searchStatus !== "ready" ||
        !profileState.searchCursor ||
        profileState.searchLoadingMore ||
        profileState.searchLoadMoreError
      ) {
        return;
      }
    } else if (
      profileState.status !== "ready" ||
      !profileState.cursor ||
      profileState.loadingMore ||
      profileState.loadMoreError
    ) {
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          void (searching ? loadMoreProfileSearch() : loadMoreProfile());
        }
      },
      { rootMargin: "400px 0px" },
    );
    observer.observe(target);
    return () => observer.disconnect();
  });
</script>

<main class="flex min-h-0 min-w-0 flex-1">
  <section
    class={cn(
      "flex min-w-0 flex-1 flex-col",
      !inWindow && "border-r border-line",
    )}
  >
    <header class="flex h-11 shrink-0 items-center border-b border-line bg-canvas">
      <div class="mx-auto flex h-full w-full max-w-content items-center gap-1 px-6">
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("profile.back")}
          title={t("profile.back")}
          onclick={handleBack}
          class="size-8 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink"
        >
          <ArrowLeft />
        </Button>
        <h1 class="text-sm font-semibold">{t("profile.title")}</h1>
        <div class="ml-auto flex items-center gap-1">
        {#if inWindow}
          <Button
            variant="outline"
            size="sm"
            aria-label={t("deck.addToDeck")}
            title={t("deck.addToDeck")}
            onclick={addProfileToDeck}
            class="h-8 gap-1.5 rounded-lg border-line px-2.5 text-xs"
          >
            <Plus class="size-3.5" />
            {t("deck.addToDeck")}
          </Button>
        {/if}
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("profile.searchPosts")}
          title={t("profile.searchPosts")}
          aria-expanded={profileSearchOpen}
          onclick={toggleProfileSearch}
          class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          <Search />
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("common.refresh")}
          title={t("common.refresh")}
          disabled={profileState.status === "loading" ||
            !isTauriRuntime() ||
            auth.status !== "ready"}
          onclick={() => void loadProfile(actor, true)}
          class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          {#if profileState.status === "loading"}
            <Spinner class="animate-spin" />
          {:else}
            <RefreshCw />
          {/if}
        </Button>
        </div>
      </div>
    </header>

    <div class="flex-1 overflow-y-auto">
      <div class="mx-auto w-full max-w-content">
        {#if !isTauriRuntime() ||
          (auth.status !== "ready" && !isAuthInProgress())}
          <TimelineState message={t("timeline.signedOut")} />
        {:else if auth.status !== "ready"}
          <TimelineState loading message={t("timeline.loading")} />
        {:else if profileState.status === "idle" ||
          profileState.status === "loading"}
          <TimelineState loading message={t("profile.loading")} />
        {:else if profileState.status === "error"}
          <TimelineState
            message={t("profile.error", {
              detail: profileState.error?.detail ?? "",
            })}
            onRetry={() => void loadProfile(actor, true)}
          />
        {:else if profileState.profile}
          {@const profile = profileState.profile}
          <div class="border-b border-line px-6 pb-6 pt-5">
            {#if profile.banner}
              <div
                class="aspect-[740/247] w-full overflow-hidden rounded-xl border border-line bg-panel-2"
              >
                <img
                  src={profile.banner}
                  alt=""
                  loading="lazy"
                  class="block size-full object-cover"
                />
              </div>
            {/if}
            <div
              class={cn(
                "grid grid-cols-1 gap-4 sm:grid-cols-[80px_minmax(0,1fr)] sm:gap-x-4",
                profile.banner && "mt-4",
              )}
            >
              <div
                class="size-20 shrink-0 overflow-hidden rounded-full border border-line bg-brand-soft"
              >
                {#if profile.avatar}
                  <img
                    src={profile.avatar}
                    alt=""
                    class="block size-full object-cover"
                  />
                {:else}
                  <span
                    class="grid size-full place-items-center text-2xl font-medium text-brand"
                  >
                    {initial}
                  </span>
                {/if}
              </div>

              <div class="min-w-0">
                <div
                  class="flex flex-wrap items-start justify-between gap-x-4 gap-y-3"
                >
                  <div class="min-w-0">
                    <h2
                      class="flex min-w-0 items-center gap-1.5 text-xl font-semibold leading-tight text-ink"
                    >
                      <span class="truncate">{displayName}</span>
                      {#if profile.verified}
                        <VerifiedBadge />
                      {/if}
                    </h2>
                    {#if hasDisplayName}
                      <p class="mt-1 truncate text-sm text-ink-muted">
                        @{profile.handle}
                      </p>
                    {/if}
                    {#if profile.liveStatus}
                      <a
                        href={profile.liveStatus.url ?? `https://bsky.app/profile/${profile.handle}`}
                        onclick={(event) => {
                          const url = profile.liveStatus?.url;
                          if (url) void openExternalLink(event, url);
                        }}
                        class="mt-2 inline-flex max-w-full items-center gap-1.5 rounded-full bg-brand-soft px-2.5 py-1 text-xs font-medium text-brand transition-opacity hover:opacity-90"
                      >
                        <Radio class="size-3.5 shrink-0" aria-hidden="true" />
                        <span class="shrink-0">{t("profile.live")}</span>
                        {#if profile.liveStatus.title}
                          <span class="truncate text-ink-muted">
                            · {profile.liveStatus.title}
                          </span>
                        {/if}
                      </a>
                    {/if}
                  </div>

                  <div class="flex shrink-0 flex-col items-end gap-1.5">
                    <div class="flex flex-wrap items-center justify-end gap-2">
                      {#if auth.account?.did !== profile.did}
                        <Button
                          variant={isFollowing ? "outline" : "default"}
                          size="sm"
                          disabled={profileState.pendingFollow ||
                            !isTauriRuntime() ||
                            auth.status !== "ready"}
                          aria-pressed={isFollowing}
                          onclick={() => {
                            if (isFollowing) {
                              unfollowOpen = true;
                            } else {
                              void toggleFollow();
                            }
                          }}
                          class={cn(
                            "h-9 gap-2 rounded-lg px-4 text-sm font-medium",
                            isFollowing &&
                              "border-line text-ink hover:border-line-strong hover:bg-panel-2",
                          )}
                        >
                          {#if profileState.pendingFollow}
                            <Spinner
                              data-icon="inline-start"
                              class="animate-spin"
                            />
                          {:else if isFollowing}
                            <UserCheck data-icon="inline-start" />
                          {:else}
                            <UserPlus data-icon="inline-start" />
                          {/if}
                          {isFollowing
                            ? t("profile.following")
                            : t("profile.follow")}
                        </Button>
                        <Button
                          variant="outline"
                          size="sm"
                          disabled={startingConvo ||
                            !isTauriRuntime() ||
                            auth.status !== "ready"}
                          onclick={() => void openMessage()}
                          class="h-9 gap-2 rounded-lg border-line px-4 text-sm font-medium text-ink hover:border-line-strong hover:bg-panel-2"
                        >
                          {#if startingConvo}
                            <Spinner
                              data-icon="inline-start"
                              class="animate-spin"
                            />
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
                              "size-9 rounded-lg border-line text-ink-muted hover:border-line-strong hover:bg-panel-2 hover:text-ink",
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
                      {:else}
                        <Button
                          variant="outline"
                          size="sm"
                          disabled={!isTauriRuntime() || auth.status !== "ready"}
                          onclick={() => (editOpen = true)}
                          class="h-9 gap-2 rounded-lg border-line px-4 text-sm font-medium text-ink hover:border-line-strong hover:bg-panel-2"
                        >
                          <Pencil data-icon="inline-start" />
                          {t("profile.edit")}
                        </Button>
                      {/if}
                      <DropdownMenu.Root>
                        <DropdownMenu.Trigger>
                          {#snippet child({ props })}
                            <Button
                              {...props}
                              variant="outline"
                              size="icon-sm"
                              aria-label={t("profile.columnsMenu")}
                              title={t("profile.columnsMenu")}
                              class="size-9 rounded-lg border-line text-ink-muted hover:border-line-strong hover:bg-panel-2 hover:text-ink"
                            >
                              <MoreHorizontal />
                            </Button>
                          {/snippet}
                        </DropdownMenu.Trigger>
                        <DropdownMenu.Content align="end" class="w-52">
                          <DropdownMenu.Item
                            onSelect={() => void copyProfileLink()}
                          >
                            <Link data-icon="inline-start" />
                            {t("profile.copyLink")}
                          </DropdownMenu.Item>
                          {#if auth.account?.did !== profile.did}
                            <DropdownMenu.Item
                              disabled={!isTauriRuntime() ||
                                auth.status !== "ready"}
                              onSelect={() => (listDialogOpen = true)}
                            >
                              <List data-icon="inline-start" />
                              {t("profile.addToList")}
                            </DropdownMenu.Item>
                            <DropdownMenu.Item
                              disabled={!isTauriRuntime() ||
                                auth.status !== "ready"}
                              onSelect={() => (starterPackDialogOpen = true)}
                            >
                              <Users data-icon="inline-start" />
                              {t("profile.addToStarterPack")}
                            </DropdownMenu.Item>
                          {/if}
                          <DropdownMenu.Separator />
                          <DropdownMenu.Label>
                            {t("profile.columnsMenu")}
                          </DropdownMenu.Label>
                          <DropdownMenu.Item onSelect={openActorProfileColumn}>
                            <UserRound data-icon="inline-start" />
                            {t("deck.addProfileColumn")}
                          </DropdownMenu.Item>
                          <DropdownMenu.Item
                            onSelect={() => openActorColumn("author", "deck.posts")}
                          >
                            <User data-icon="inline-start" />
                            {t("deck.addPostsColumn")}
                          </DropdownMenu.Item>
                          <DropdownMenu.Item
                            onSelect={() =>
                              openActorColumn("author-media", "deck.myMedia")}
                          >
                            <Image data-icon="inline-start" />
                            {t("deck.addMediaColumn")}
                          </DropdownMenu.Item>
                          <DropdownMenu.Item
                            onSelect={() =>
                              openActorColumn("author-replies", "deck.replies")}
                          >
                            <MessageCircle data-icon="inline-start" />
                            {t("deck.addRepliesColumn")}
                          </DropdownMenu.Item>
                          <DropdownMenu.Item
                            onSelect={() =>
                              openActorColumn("author-reposts", "deck.reposts")}
                          >
                            <Repeat data-icon="inline-start" />
                            {t("deck.addRepostsColumn")}
                          </DropdownMenu.Item>
                          <DropdownMenu.Item
                            onSelect={() =>
                              openActorColumn("author-likes", "deck.likes")}
                          >
                            <Heart data-icon="inline-start" />
                            {t("deck.addLikesColumn")}
                          </DropdownMenu.Item>
                          {#if auth.account?.did !== profile.did}
                            <DropdownMenu.Separator />
                            <DropdownMenu.Item
                              disabled={moderationPending}
                              onSelect={() => void toggleMute()}
                            >
                              <VolumeX data-icon="inline-start" />
                              {isMuted
                                ? t("profile.unmute")
                                : t("profile.mute")}
                            </DropdownMenu.Item>
                            <DropdownMenu.Item
                              disabled={moderationPending}
                              onSelect={() => void toggleBlock()}
                            >
                              <Ban data-icon="inline-start" />
                              {isBlocked
                                ? t("profile.unblock")
                                : t("profile.block")}
                            </DropdownMenu.Item>
                            <DropdownMenu.Item
                              onSelect={() => (reportOpen = true)}
                            >
                              <Flag data-icon="inline-start" />
                              {t("profile.report")}
                            </DropdownMenu.Item>
                          {/if}
                        </DropdownMenu.Content>
                      </DropdownMenu.Root>
                    </div>
                    {#if auth.account?.did !== profile.did}
                      {#if profileState.followError}
                        <p
                          class="max-w-[280px] text-right text-xs leading-relaxed text-danger"
                        >
                          {t("profile.actionError", {
                            detail: profileState.followError.detail ?? "",
                          })}
                        </p>
                      {/if}
                      {#if messageError}
                        <p
                          class="max-w-[280px] text-right text-xs leading-relaxed text-danger"
                        >
                          {messageError}
                        </p>
                      {/if}
                      {#if moderationError}
                        <p
                          class="max-w-[280px] text-right text-xs leading-relaxed text-danger"
                        >
                          {moderationError}
                        </p>
                      {/if}
                    {/if}
                  </div>
                </div>

                {#if profile.description}
                  <p
                    class="mt-3 max-w-[560px] whitespace-pre-wrap text-sm leading-relaxed text-ink"
                  >
                    {profile.description}
                  </p>
                {/if}
                {#if profile.links && profile.links.length > 0}
                  <div class="mt-3 flex flex-wrap gap-1.5">
                    {#each profile.links as link (link.uri)}
                      <button
                        type="button"
                        onclick={(event) =>
                          void openExternalLink(event, link.url)}
                        title={link.url}
                        class="inline-flex max-w-full items-center gap-1.5 rounded-full border border-line bg-panel-2 px-2.5 py-1 text-xs text-ink transition-colors hover:border-line-strong hover:text-brand"
                      >
                        {#if link.icon}
                          <img
                            src={link.icon}
                            alt=""
                            loading="lazy"
                            decoding="async"
                            class="size-3.5 shrink-0 rounded-sm object-contain"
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
                    class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-ink-muted"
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
                    class="mt-3 flex max-w-full items-center gap-2 text-left text-xs text-ink-muted hover:underline"
                  >
                    <span class="flex shrink-0 items-center gap-1">
                      {#each knownFollowerPreview as follower (follower.did)}
                        {#if follower.avatar}
                          <img
                            src={follower.avatar}
                            alt=""
                            loading="lazy"
                            class="size-5 rounded-full border border-canvas bg-panel-2 object-cover"
                          />
                        {:else}
                          <span
                            class="grid size-5 place-items-center rounded-full border border-canvas bg-brand-soft text-[10px] font-medium text-brand"
                          >
                            {[
                              ...(follower.displayName?.trim() ||
                                follower.handle),
                            ][0]?.toUpperCase() || "U"}
                          </span>
                        {/if}
                      {/each}
                    </span>
                    <span class="truncate">{knownFollowersLabel}</span>
                  </button>
                {/if}

                <div
                  class="mt-4 flex flex-wrap items-center gap-x-6 gap-y-1 border-t border-line pt-4 text-sm"
                >
                  <p class="flex items-baseline gap-1.5">
                    <span class="font-medium tabular-nums text-ink">
                      {count(profile.posts)}
                    </span>
                    <span class="text-ink-muted">{t("profile.posts")}</span>
                  </p>
                  <button
                    type="button"
                    onclick={() => void openFollowList(profile.did, "follows")}
                    class="flex cursor-pointer items-baseline gap-1.5 hover:underline"
                  >
                    <span class="font-medium tabular-nums text-ink">
                      {count(profile.follows)}
                    </span>
                    <span class="text-ink-muted">{t("profile.follows")}</span>
                  </button>
                  <button
                    type="button"
                    onclick={() => void openFollowList(profile.did, "followers")}
                    class="flex cursor-pointer items-baseline gap-1.5 hover:underline"
                  >
                    <span class="font-medium tabular-nums text-ink">
                      {count(profile.followers)}
                    </span>
                    <span class="text-ink-muted">
                      {t("profile.followers")}
                    </span>
                  </button>
                </div>
              </div>
            </div>
          </div>

          {#if profileSearchOpen}
            <form
              onsubmit={(event) => {
                event.preventDefault();
                void runProfileSearch();
              }}
              class="flex items-center gap-2 border-b border-line px-6 py-3"
            >
              <div class="relative min-w-0 flex-1">
                <Search
                  class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-ink-faint"
                />
                <Input
                  type="search"
                  bind:value={profileState.searchQuery}
                  placeholder={t("profile.searchPlaceholder")}
                  aria-label={t("profile.searchPlaceholder")}
                  class="h-9 rounded-lg border-line bg-panel-2 pl-9 pr-3 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
                />
              </div>
              <Button
                type="submit"
                size="sm"
                disabled={!isTauriRuntime() ||
                  auth.status !== "ready" ||
                  profileState.searchQuery.trim().length === 0}
                class="h-9 rounded-lg px-3 text-sm font-medium"
              >
                {t("nav.search")}
              </Button>
              <Button
                type="button"
                variant="outline"
                size="icon-sm"
                aria-label={t("profile.searchClear")}
                title={t("profile.searchClear")}
                onclick={closeProfileSearch}
                class="h-9 w-9 shrink-0 rounded-lg border-line bg-transparent text-ink-muted hover:bg-panel-2 hover:text-ink"
              >
                <X />
              </Button>
            </form>
          {/if}

          {#if profileState.searchSubmitted}
            {#if profileState.searchStatus === "loading"}
              <div
                class="flex items-center justify-center gap-2 px-6 py-8 text-xs text-ink-faint"
              >
                <Spinner class="size-4 animate-spin" />
                {t("search.loading")}
              </div>
            {:else if profileState.searchStatus === "error"}
              <div class="flex flex-col items-center gap-2 px-6 py-8">
                <p class="text-xs leading-relaxed text-ink-faint">
                  {t("search.error", {
                    detail: profileState.searchError?.detail ?? "",
                  })}
                </p>
                <Button
                  variant="outline"
                  size="sm"
                  class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                  onclick={() => void runProfileSearch()}
                >
                  {t("timeline.retry")}
                </Button>
              </div>
            {:else if profileState.searchStatus === "ready"}
              {#if profileState.searchPosts.length === 0}
                <p class="px-6 py-8 text-sm text-ink-faint">
                  {t("search.empty")}
                </p>
              {:else}
                <div>
                  {#each profileState.searchPosts as post, index (post.id)}
                    <LazyPostCard {post} eager={index < 8} />
                  {/each}
                </div>
                {#if profileState.searchLoadingMore ||
                  profileState.searchLoadMoreError ||
                  profileState.searchCursor}
                  <div class="flex flex-col items-center gap-2 px-6 py-4">
                    <div
                      bind:this={sentinel}
                      class="h-px w-full"
                      aria-hidden="true"
                    ></div>
                    {#if profileState.searchLoadingMore}
                      <span
                        class="flex items-center gap-2 text-xs text-ink-faint"
                      >
                        <Spinner class="animate-spin" />
                        {t("timeline.loadingMore")}
                      </span>
                    {:else if profileState.searchLoadMoreError}
                      <p class="text-xs text-ink-faint">
                        {t("search.error", {
                          detail:
                            profileState.searchLoadMoreError.detail ?? "",
                        })}
                      </p>
                      <Button
                        variant="outline"
                        size="sm"
                        class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                        onclick={() => void loadMoreProfileSearch()}
                      >
                        {t("timeline.retry")}
                      </Button>
                    {/if}
                  </div>
                {/if}
              {/if}
            {:else}
              <p class="px-6 py-8 text-sm text-ink-faint">
                {t("search.hint")}
              </p>
            {/if}
          {:else}
          <ProfileTabs
            tab={profileState.tab}
            onSelect={(tab) => void setProfileTab(tab)}
          />

          {#if profileState.standardSite.length > 0}
            <section class="border-b border-line px-6 py-5">
              <div
                class="mb-3 flex items-center gap-2 text-xs text-ink-muted"
              >
                <StandardSiteLogo class="size-4 text-brand" />
                <h2 class="font-medium text-ink">
                  {t("profile.standardSite")}
                </h2>
              </div>
              <div class="flex flex-col gap-2">
                {#each profileState.standardSite as article, index (article.uri)}
                  <a
                    href={article.url}
                    onclick={(event) =>
                      void openExternalLink(event, article.url)}
                    class={cn(
                      "group block rounded-xl border border-line bg-panel transition-colors hover:border-line-strong hover:bg-panel-2",
                      index === 0 ? "p-4" : "px-4 py-3",
                    )}
                  >
                    <div
                      class="flex items-baseline justify-between gap-3 text-xs text-ink-faint"
                    >
                      <span class="truncate">
                        {article.siteName?.trim() || hostOf(article.url)}
                      </span>
                      {#if article.publishedAt}
                        <span class="shrink-0 tabular-nums">
                          {formatPublished(article.publishedAt)}
                        </span>
                      {/if}
                    </div>
                    <div
                      class="mt-1.5 flex items-start justify-between gap-3"
                    >
                      <h3
                        class={cn(
                          "font-medium leading-snug text-ink group-hover:underline",
                          index === 0 ? "text-base" : "text-sm",
                        )}
                      >
                        {article.title}
                      </h3>
                      <ArrowUpRight
                        class="mt-0.5 shrink-0 text-ink-faint transition-colors group-hover:text-ink"
                      />
                    </div>
                    {#if index === 0 && article.description}
                      <p
                        class="mt-2 line-clamp-2 text-sm leading-relaxed text-ink-muted"
                      >
                        {article.description}
                      </p>
                    {/if}
                  </a>
                {/each}
              </div>
            </section>
          {/if}

          {#if profileState.tab === "feeds" ||
            profileState.tab === "lists" ||
            profileState.tab === "starterPacks"}
            {#if profileState.tabStatus === "loading"}
              <div
                class="flex items-center justify-center gap-2 px-6 py-8 text-xs text-ink-faint"
              >
                <Spinner class="size-4 animate-spin" />
                {t("timeline.loading")}
              </div>
            {:else if profileState.tabStatus === "error"}
              <div class="flex flex-col items-center gap-2 px-6 py-8">
                <p class="text-xs leading-relaxed text-ink-faint">
                  {t("profile.error", {
                    detail: profileState.tabError?.detail ?? "",
                  })}
                </p>
                <Button
                  variant="outline"
                  size="sm"
                  class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                  onclick={() => void retryProfileTab()}
                >
                  {t("timeline.retry")}
                </Button>
              </div>
            {:else}
              <ProfileExtrasList
                tab={profileState.tab}
                feeds={profileState.feeds}
                lists={profileState.lists}
                starterPacks={profileState.starterPacks}
              />
            {/if}
          {:else if profileState.tabStatus === "loading"}
            <div
              class="flex items-center justify-center gap-2 px-6 py-8 text-xs text-ink-faint"
            >
              <Spinner class="size-4 animate-spin" />
              {t("timeline.loading")}
            </div>
          {:else if profileState.tabStatus === "error"}
            <div class="flex flex-col items-center gap-2 px-6 py-8">
              <p class="text-xs leading-relaxed text-ink-faint">
                {t("profile.error", {
                  detail: profileState.tabError?.detail ?? "",
                })}
              </p>
              <Button
                variant="outline"
                size="sm"
                class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                onclick={() => void retryProfileTab()}
              >
                {t("timeline.retry")}
              </Button>
            </div>
          {:else if profileState.posts.length === 0}
            <p class="px-6 py-8 text-sm text-ink-faint">
              {t(`profile.emptyTab.${profileState.tab}`)}
            </p>
          {:else}
            <div>
              {#each profileState.posts as post, index (post.id)}
                <LazyPostCard
                  {post}
                  pinned={profileState.profile?.pinnedPost === post.id}
                  eager={index < 8}
                />
              {/each}
            </div>
            {#if profileState.tabStatus === "ready" &&
              (profileState.loadingMore ||
                profileState.loadMoreError ||
                profileState.cursor)}
              <div class="flex flex-col items-center gap-2 px-6 py-4">
                <div bind:this={sentinel} class="h-px w-full" aria-hidden="true"></div>
                {#if profileState.loadingMore}
                  <span class="flex items-center gap-2 text-xs text-ink-faint">
                    <Spinner class="animate-spin" />
                    {t("timeline.loadingMore")}
                  </span>
                {:else if profileState.loadMoreError}
                  <p class="text-xs text-ink-faint">
                    {t("profile.error", {
                      detail: profileState.loadMoreError.detail ?? "",
                    })}
                  </p>
                  <Button
                    variant="outline"
                    size="sm"
                    class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                    onclick={() => void loadMoreProfile()}
                  >
                    {t("timeline.retry")}
                  </Button>
                {/if}
              </div>
            {/if}
          {/if}
          {/if}
        {:else}
          <TimelineState message={t("profile.empty")} />
        {/if}
      </div>
    </div>
  </section>

  <ProfileEditDialog
    bind:open={editOpen}
    profile={profileState.profile}
    onSaved={() => void loadProfile(actor, true)}
  />
  <ProfileCollectionDialog
    bind:open={listDialogOpen}
    mode="list"
    actor={profileState.profile
      ? {
          did: profileState.profile.did,
          handle: profileState.profile.handle,
        }
      : null}
  />
  <ProfileCollectionDialog
    bind:open={starterPackDialogOpen}
    mode="starterPack"
    actor={profileState.profile
      ? {
          did: profileState.profile.did,
          handle: profileState.profile.handle,
        }
      : null}
  />
  <SubscribeProfileDialog
    bind:open={activityDialogOpen}
    profile={profileState.profile}
    saving={profileState.activityPending}
    error={profileState.activityError}
    onSave={updateActivitySubscription}
  />
  <UnfollowConfirmDialog
    bind:open={unfollowOpen}
    handle={profileState.profile?.handle ?? ""}
    pending={profileState.pendingFollow}
    onConfirm={() => void toggleFollow()}
  />
  <ReportDialog
    bind:open={reportOpen}
    subject={profileState.profile
      ? {
          type: "actor",
          did: profileState.profile.did,
          handle: profileState.profile.handle,
        }
      : null}
  />
</main>
