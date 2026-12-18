<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import PostCard from "./PostCard.svelte";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { t } from "$lib/state/i18n.svelte";
  import { openProfileView } from "$lib/state/navigation.svelte";
  import {
    closePostReactions,
    loadMorePostReactions,
    loadPostReactions,
    postReactionsUi,
    switchPostReactionsTab,
    type PostReactionsTab,
  } from "$lib/state/postReactions.svelte";
  import { cn } from "$lib/domain/utils";

  const tabs: { id: PostReactionsTab; labelKey: string }[] = [
    { id: "likes", labelKey: "reactions.tabLikes" },
    { id: "reposts", labelKey: "reactions.tabReposts" },
    { id: "quotes", labelKey: "reactions.tabQuotes" },
  ];

  const open = $derived(postReactionsUi.open);
  const empty = $derived(
    postReactionsUi.tab === "quotes"
      ? postReactionsUi.posts.length === 0
      : postReactionsUi.actors.length === 0,
  );

  function actorName(actor: { displayName?: string | null; handle: string }) {
    return actor.displayName?.trim() || actor.handle;
  }

  function actorInitial(actor: { displayName?: string | null; handle: string }) {
    return [...actorName(actor)][0]?.toUpperCase() || "U";
  }

  function openActor(did: string) {
    closePostReactions();
    openProfileView(did);
  }
</script>

<Dialog.Root
  open={open}
  onOpenChange={(next) => {
    if (!next) closePostReactions();
  }}
>
  <Dialog.Content class={settingsDialogClass("medium")}>
    <Dialog.Header>
      <Dialog.Title>{t("reactions.title")}</Dialog.Title>
    </Dialog.Header>

    <div
      class="flex shrink-0 items-center gap-1 border-b border-line pb-2"
      role="tablist"
      aria-label={t("reactions.title")}
    >
      {#each tabs as tab (tab.id)}
        <button
          type="button"
          role="tab"
          aria-selected={postReactionsUi.tab === tab.id}
          onclick={() => switchPostReactionsTab(tab.id)}
          class={cn(
            "h-8 rounded-lg px-3 text-xs transition-colors",
            postReactionsUi.tab === tab.id
              ? "bg-panel-2 font-medium text-ink"
              : "text-ink-muted hover:bg-panel-2 hover:text-ink",
          )}
        >
          {t(tab.labelKey)}
        </button>
      {/each}
    </div>

    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-2 overflow-y-auto">
      {#if postReactionsUi.status === "loading"}
        <div class="flex items-center justify-center gap-2 py-8 text-xs text-ink-faint">
          <LoaderCircle class="size-4 animate-spin" />
          {t("timeline.loading")}
        </div>
      {:else if postReactionsUi.status === "error"}
        <div class="flex flex-col items-center gap-2 py-8">
          <p class="text-xs leading-relaxed text-ink-faint">
            {t("reactions.error", {
              detail: postReactionsUi.error?.detail ?? "",
            })}
          </p>
          <Button
            variant="outline"
            size="sm"
            class="h-8 rounded-lg border-line px-3 text-sm text-ink-muted hover:text-ink"
            onclick={() => void loadPostReactions(true)}
          >
            {t("timeline.retry")}
          </Button>
        </div>
      {:else if empty}
        <p class="py-8 text-center text-sm text-ink-faint">
          {t(`reactions.empty.${postReactionsUi.tab}`)}
        </p>
      {:else if postReactionsUi.tab === "quotes"}
        <div class="overflow-hidden rounded-lg border border-line">
          {#each postReactionsUi.posts as post (post.id)}
            <PostCard {post} compact />
          {/each}
        </div>
      {:else}
        <div class="flex flex-col">
          {#each postReactionsUi.actors as actor (actor.did)}
            <button
              type="button"
              onclick={() => openActor(actor.did)}
              class="flex w-full items-start gap-3 rounded-lg px-2 py-2.5 text-left transition-colors hover:bg-panel-2"
            >
              <Avatar class="size-9">
                {#if actor.avatar}
                  <AvatarImage src={actor.avatar} alt="" />
                {/if}
                <AvatarFallback class="bg-brand-soft text-xs font-medium text-brand">
                  {actorInitial(actor)}
                </AvatarFallback>
              </Avatar>
              <span class="min-w-0 flex-1">
                <span class="block truncate text-sm font-medium text-ink">
                  {actorName(actor)}
                </span>
                <span class="block truncate text-xs text-ink-faint">
                  @{actor.handle}
                </span>
                {#if actor.description}
                  <span class="mt-0.5 block line-clamp-2 text-xs leading-relaxed text-ink-muted">
                    {actor.description}
                  </span>
                {/if}
              </span>
            </button>
          {/each}
        </div>
      {/if}

      {#if postReactionsUi.status === "ready" && postReactionsUi.cursor}
        <div class="flex flex-col items-center gap-1 py-2">
          {#if postReactionsUi.loadMoreError}
            <p class="text-xs text-danger">
              {t("reactions.error", {
                detail: postReactionsUi.loadMoreError.detail ?? "",
              })}
            </p>
          {/if}
          <Button
            variant="ghost"
            size="sm"
            disabled={postReactionsUi.loadingMore}
            onclick={() => void loadMorePostReactions()}
            class="h-7 rounded-lg px-2 text-xs text-ink-faint hover:text-ink"
          >
            {#if postReactionsUi.loadingMore}
              <LoaderCircle class="size-4 animate-spin" />
            {/if}
            {t("common.loadMore")}
          </Button>
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        size="sm"
        onclick={closePostReactions}
        class="h-8 rounded-lg px-3 text-sm font-medium"
      >
        {t("common.close")}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
