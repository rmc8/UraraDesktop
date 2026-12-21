<script lang="ts">
  import { untrack } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import { Spinner } from "$lib/components/ui/spinner";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import UserPlus from "@lucide/svelte/icons/user-plus";
  import * as Dialog from "$lib/components/ui/dialog";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import TimelineState from "../post/TimelineState.svelte";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { errorText } from "$lib/state/errorText";
  import { t } from "$lib/state/i18n.svelte";
  import {
    goBack,
    openFeedView,
    openProfileView,
  } from "$lib/state/navigation.svelte";
  import {
    clearStarterPack,
    deleteStarterPack,
    followAllStarterPack,
    loadStarterPack,
    starterPackState,
  } from "$lib/state/starterPack.svelte";
  import { removeStarterPackFromProfile } from "$lib/state/profile.svelte";
  import type { ActorResult } from "$lib/domain/actorModel";

  let { uri }: { uri: string } = $props();

  const detail = $derived(starterPackState.detail);
  const isOwn = $derived(
    Boolean(
      detail && auth.account?.did && detail.creatorDid === auth.account.did,
    ),
  );
  let deleteOpen = $state(false);

  async function confirmDelete(): Promise<void> {
    if (!detail || starterPackState.deleting) return;
    const uri = detail.uri;
    const ok = await deleteStarterPack(uri);
    if (!ok) return;
    deleteOpen = false;
    removeStarterPackFromProfile(uri);
    clearStarterPack();
    goBack();
  }

  $effect(() => {
    const current = uri;
    const status = auth.status;
    const selection = auth.selection;
    const loadedUri = starterPackState.uri;
    const packStatus = starterPackState.status;
    if (!isTauriRuntime() || status !== "ready" || !current) return;
    if (loadedUri === current && packStatus !== "idle" && packStatus !== "error") {
      return;
    }
    void selection;
    untrack(() => void loadStarterPack(current));
  });

  function memberName(member: ActorResult) {
    return member.displayName?.trim() || member.handle;
  }

  function memberInitial(member: ActorResult) {
    return [...memberName(member)][0]?.toUpperCase() || "U";
  }
</script>

<main class="flex min-w-60 flex-1">
  <section class="flex min-w-0 flex-1 flex-col border-r border-line">
    <header class="flex h-11 shrink-0 items-center border-b border-line bg-canvas">
      <div
        class="mx-auto flex h-full w-full max-w-content items-center gap-1 px-6"
      >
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
          {detail?.name || t("starterPack.title")}
        </h1>
        {#if isOwn}
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("starterPack.delete")}
            title={t("starterPack.delete")}
            disabled={starterPackState.deleting}
            onclick={() => (deleteOpen = true)}
            class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-danger"
          >
            <Trash2 />
          </Button>
        {/if}
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("common.refresh")}
          title={t("common.refresh")}
          disabled={starterPackState.status === "loading" ||
            !isTauriRuntime() ||
            auth.status !== "ready"}
          onclick={() => void loadStarterPack(uri, true)}
          class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          {#if starterPackState.status === "loading"}
            <Spinner class="animate-spin" />
          {:else}
            <RefreshCw />
          {/if}
        </Button>
      </div>
    </header>

    <div class="flex-1 overflow-y-auto">
      <div class="mx-auto w-full max-w-content">
        {#if !isTauriRuntime() ||
          (auth.status !== "ready" && !isAuthInProgress())}
          <TimelineState message={t("timeline.signedOut")} />
        {:else if auth.status !== "ready"}
          <TimelineState loading message={t("timeline.loading")} />
        {:else if starterPackState.status === "loading" ||
          starterPackState.status === "idle"}
          <TimelineState loading message={t("timeline.loading")} />
        {:else if starterPackState.status === "error"}
          <TimelineState
            message={errorText("starterPack.error", starterPackState.error)}
            onRetry={() => void loadStarterPack(uri, true)}
          />
        {:else if detail}
          <section class="flex flex-col gap-4 border-b border-line px-6 py-5">
            <div class="flex items-start gap-3">
              <Avatar class="size-12">
                {#if detail.creatorAvatar}
                  <AvatarImage src={detail.creatorAvatar} alt="" />
                {/if}
                <AvatarFallback class="bg-brand-soft text-base font-medium text-brand">
                  {[...(detail.creatorName || detail.creatorHandle)][0]?.toUpperCase() || "U"}
                </AvatarFallback>
              </Avatar>
              <div class="min-w-0 flex-1">
                <h2 class="text-base font-semibold leading-snug text-ink">
                  {detail.name}
                </h2>
                <button
                  type="button"
                  onclick={() => openProfileView(detail.creatorDid)}
                  class="mt-0.5 block truncate text-sm text-ink-muted hover:underline"
                >
                  {t("starterPack.createdBy", {
                    handle: detail.creatorHandle,
                  })}
                </button>
                {#if typeof detail.joinedAllTimeCount === "number"}
                  <p class="mt-1 text-xs tabular-nums text-ink-faint">
                    {t("starterPack.joinCount", {
                      count: detail.joinedAllTimeCount,
                    })}
                  </p>
                {/if}
              </div>
            </div>

            {#if detail.description}
              <p class="whitespace-pre-wrap break-words text-sm leading-relaxed text-ink-muted">
                {detail.description}
              </p>
            {/if}

            <div class="flex flex-col gap-2">
              <Button
                size="sm"
                disabled={starterPackState.following ||
                  auth.status !== "ready" ||
                  detail.members.length === 0}
                onclick={() => void followAllStarterPack(uri)}
                class="h-9 w-full gap-2 rounded-lg text-sm font-medium"
              >
                {#if starterPackState.following}
                  <Spinner class="animate-spin" />
                {:else}
                  <UserPlus class="size-4" />
                {/if}
                {t("starterPack.followAll")}
              </Button>
              {#if starterPackState.followResult}
                {@const result = starterPackState.followResult}
                <p class="text-xs text-ink-muted" role="status">
                  {t("starterPack.followResult", {
                    followed: result.followed,
                    already: result.alreadyFollowing,
                    failed: result.failed,
                  })}
                </p>
              {/if}
              {#if starterPackState.followError}
                <p class="text-xs leading-relaxed text-danger">
                  {errorText("starterPack.followError", starterPackState.followError)}
                </p>
              {/if}
            </div>
          </section>

          {#if detail.members.length > 0}
            <section>
              <h2 class="border-b border-line px-6 py-3 text-xs font-medium text-ink-faint">
                {t("starterPack.members")}
                <span class="ml-1 font-mono tabular-nums">
                  {detail.listItemCount ?? detail.members.length}
                </span>
              </h2>
              {#each detail.members as member (member.did)}
                <button
                  type="button"
                  onclick={() => openProfileView(member.did)}
                  class="flex w-full items-start gap-3 border-b border-line px-6 py-3 text-left transition-colors hover:bg-ink/5"
                >
                  <Avatar class="size-9">
                    {#if member.avatar}
                      <AvatarImage src={member.avatar} alt="" />
                    {/if}
                    <AvatarFallback class="bg-brand-soft text-xs font-medium text-brand">
                      {memberInitial(member)}
                    </AvatarFallback>
                  </Avatar>
                  <span class="min-w-0 flex-1">
                    <span class="block truncate text-sm font-medium text-ink">
                      {memberName(member)}
                    </span>
                    <span class="block truncate text-xs text-ink-faint">
                      @{member.handle}
                    </span>
                    {#if member.description}
                      <span class="mt-0.5 block line-clamp-2 break-words text-xs leading-relaxed text-ink-muted">
                        {member.description}
                      </span>
                    {/if}
                  </span>
                </button>
              {/each}
            </section>
          {/if}

          {#if detail.feeds.length > 0}
            <section>
              <h2 class="border-b border-line px-6 py-3 text-xs font-medium text-ink-faint">
                {t("starterPack.feeds")}
              </h2>
              {#each detail.feeds as feed (feed.uri)}
                <button
                  type="button"
                  onclick={() =>
                    openFeedView({ kind: "feed", uri: feed.uri }, feed.title)}
                  class="flex w-full items-start gap-3 border-b border-line px-6 py-3 text-left transition-colors hover:bg-ink/5"
                >
                  {#if feed.avatar}
                    <img
                      src={feed.avatar}
                      alt=""
                      loading="lazy"
                      decoding="async"
                      class="size-9 shrink-0 rounded-lg bg-panel-2 object-cover"
                    />
                  {:else}
                    <span class="grid size-9 shrink-0 place-items-center rounded-lg bg-panel-2 text-xs font-medium text-ink-muted">
                      {[...feed.title][0]?.toUpperCase() || "F"}
                    </span>
                  {/if}
                  <span class="min-w-0 flex-1">
                    <span class="block truncate text-sm font-medium text-ink">
                      {feed.title}
                    </span>
                    {#if feed.description}
                      <span class="mt-0.5 block line-clamp-2 break-words text-xs leading-relaxed text-ink-muted">
                        {feed.description}
                      </span>
                    {/if}
                  </span>
                </button>
              {/each}
            </section>
          {/if}
        {:else}
          <TimelineState message={t("timeline.empty")} />
        {/if}
      </div>
    </div>
  </section>
</main>

{#if deleteOpen}
  <Dialog.Root bind:open={deleteOpen}>
    <Dialog.Content class={settingsDialogClass("small")}>
      <Dialog.Header>
        <Dialog.Title>{t("starterPack.deleteTitle")}</Dialog.Title>
      </Dialog.Header>
      <div class="flex flex-col gap-4">
        <p class="text-sm leading-relaxed text-ink-muted">
          {t("starterPack.deleteDescription", {
            name: detail?.name ?? "",
          })}
        </p>
        {#if starterPackState.deleteError}
          <p class="text-xs leading-relaxed text-danger">
            {errorText("starterPack.deleteError", starterPackState.deleteError)}
          </p>
        {/if}
        <div class="flex justify-end gap-2">
          <Button
            variant="outline"
            size="sm"
            disabled={starterPackState.deleting}
            onclick={() => (deleteOpen = false)}
            class="h-8 rounded-lg px-3 text-xs"
          >
            {t("common.cancel")}
          </Button>
          <Button
            variant="destructive"
            size="sm"
            disabled={starterPackState.deleting}
            onclick={() => void confirmDelete()}
            class="h-8 rounded-lg px-3 text-xs"
          >
            {#if starterPackState.deleting}
              <Spinner class="animate-spin" />
            {/if}
            {t("starterPack.deleteConfirm")}
          </Button>
        </div>
      </div>
    </Dialog.Content>
  </Dialog.Root>
{/if}
