<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Tabs from "$lib/components/ui/tabs";
  import { Button } from "$lib/components/ui/button";
  import VerifiedBadge from "./VerifiedBadge.svelte";
  import {
    closeFollowList,
    followListState,
    loadFollowList,
    loadMoreFollowList,
    setFollowTab,
  } from "$lib/state/followList.svelte";
  import type { FollowTab } from "$lib/domain/followModel";
  import { t } from "$lib/state/i18n.svelte";
  import { navigate } from "$lib/state/navigation.svelte";

  function openActor(did: string) {
    closeFollowList();
    navigate({ kind: "profile", actor: did });
  }
</script>

{#snippet actorRow(actor: {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  description?: string | null;
  verified?: boolean;
})}
  {@const name = actor.displayName?.trim() || actor.handle}
  <button
    type="button"
    onclick={() => openActor(actor.did)}
    class="flex w-full items-start gap-3 border-b border-line px-5 py-4 text-left transition-colors hover:bg-panel-2/60"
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

<Dialog.Root bind:open={followListState.open}>
  <Dialog.Content
    class="flex max-h-[70vh] flex-col gap-0 overflow-hidden p-0 sm:max-w-md"
  >
    <Dialog.Header class="gap-1 border-b border-line px-5 pb-0 pt-4 text-left">
      <Dialog.Title class="text-base">{t("profile.followListTitle")}</Dialog.Title>
      <Tabs.Root
        value={followListState.tab}
        onValueChange={(value) => void setFollowTab(value as FollowTab)}
      >
        <Tabs.List
          variant="line"
          class="mt-2 h-9 w-auto justify-start gap-1 rounded-none p-0"
        >
          <Tabs.Trigger
            value="follows"
            class="h-full flex-none px-3 text-sm font-normal text-ink-muted after:bg-brand hover:text-ink data-active:font-medium data-active:text-ink"
          >
            {t("profile.follows")}
          </Tabs.Trigger>
          <Tabs.Trigger
            value="followers"
            class="h-full flex-none px-3 text-sm font-normal text-ink-muted after:bg-brand hover:text-ink data-active:font-medium data-active:text-ink"
          >
            {t("profile.followers")}
          </Tabs.Trigger>
        </Tabs.List>
      </Tabs.Root>
    </Dialog.Header>

    <div class="min-h-0 flex-1 overflow-y-auto">
      {#if followListState.status === "idle" ||
        followListState.status === "loading"}
        <p
          class="flex items-center justify-center gap-2 px-5 py-8 text-sm text-ink-faint"
        >
          <LoaderCircle class="animate-spin" />
          {t("timeline.loading")}
        </p>
      {:else if followListState.status === "error"}
        <div class="flex flex-col items-center gap-3 px-5 py-8 text-center">
          <p class="text-sm text-ink-muted">
            {t("profile.followListError", {
              detail: followListState.error?.detail ?? "",
            })}
          </p>
          <Button
            variant="outline"
            size="sm"
            class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
            onclick={() => void loadFollowList()}
          >
            {t("timeline.retry")}
          </Button>
        </div>
      {:else if followListState.actors.length === 0}
        <p class="px-5 py-8 text-center text-sm text-ink-faint">
          {followListState.tab === "follows"
            ? t("profile.followsEmpty")
            : t("profile.followersEmpty")}
        </p>
      {:else}
        <div>
          {#each followListState.actors as actor (actor.did)}
            {@render actorRow(actor)}
          {/each}
        </div>
        {#if followListState.loadingMore ||
          followListState.loadMoreError ||
          followListState.cursor}
          <div class="flex flex-col items-center gap-2 px-5 py-4">
            {#if followListState.loadingMore}
              <span class="flex items-center gap-2 text-xs text-ink-faint">
                <LoaderCircle class="animate-spin" />
                {t("timeline.loadingMore")}
              </span>
            {:else if followListState.loadMoreError}
              <p class="text-xs text-ink-faint">
                {t("profile.followListError", {
                  detail: followListState.loadMoreError.detail ?? "",
                })}
              </p>
              <Button
                variant="outline"
                size="sm"
                class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                onclick={() => void loadMoreFollowList()}
              >
                {t("timeline.retry")}
              </Button>
            {:else if followListState.cursor}
              <Button
                variant="outline"
                size="sm"
                class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
                onclick={() => void loadMoreFollowList()}
              >
                {t("common.loadMore")}
              </Button>
            {/if}
          </div>
        {/if}
      {/if}
    </div>
  </Dialog.Content>
</Dialog.Root>
