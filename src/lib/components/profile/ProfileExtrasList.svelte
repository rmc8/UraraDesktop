<script lang="ts">
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import type {
    ActorFeedSummary,
    ActorListSummary,
    StarterPackSummary,
  } from "$lib/domain/discoveryModel";
  import { t } from "$lib/state/i18n.svelte";
  import {
    navigate,
    openFeedView,
  } from "$lib/state/navigation.svelte";
  import { cn } from "$lib/domain/utils";

  let {
    tab,
    feeds = [],
    lists = [],
    starterPacks = [],
    compact = false,
  }: {
    tab: "feeds" | "lists" | "starterPacks";
    feeds?: ActorFeedSummary[];
    lists?: ActorListSummary[];
    starterPacks?: StarterPackSummary[];
    compact?: boolean;
  } = $props();

  function openList(list: ActorListSummary) {
    openFeedView({ kind: "list", uri: list.uri }, list.name);
  }

  function openStarterPack(pack: StarterPackSummary) {
    navigate({ kind: "starterPack", uri: pack.uri });
  }

  function initial(name: string) {
    return [...name.trim()][0]?.toUpperCase() || "U";
  }
</script>

<div class={compact ? "flex flex-col" : "flex flex-col"}>
  {#if tab === "feeds"}
    {#if feeds.length === 0}
      <p class={compact ? "px-4 py-6 text-sm text-ink-faint" : "px-6 py-8 text-sm text-ink-faint"}>
        {t("profile.emptyTab.feeds")}
      </p>
    {:else}
      {#each feeds as feed (feed.uri)}
        <button
          type="button"
          onclick={() => openFeedView({ kind: "feed", uri: feed.uri }, feed.title)}
          class={cn(
            "flex w-full items-start gap-3 border-b border-line text-left transition-colors hover:bg-panel-2/60",
            compact ? "px-4 py-3" : "px-6 py-4",
          )}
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
              {initial(feed.title)}
            </span>
          {/if}
          <span class="min-w-0 flex-1">
            <span class="block truncate text-sm font-medium text-ink">
              {feed.title}
            </span>
            {#if feed.creatorHandle}
              <span class="block truncate text-xs text-ink-faint">
                @{feed.creatorHandle}
              </span>
            {/if}
            {#if feed.description}
              <span class="mt-0.5 block line-clamp-2 break-words text-xs leading-relaxed text-ink-muted">
                {feed.description}
              </span>
            {/if}
          </span>
          {#if typeof feed.likeCount === "number"}
            <span class="shrink-0 font-mono text-xs tabular-nums text-ink-faint">
              {feed.likeCount}
            </span>
          {/if}
        </button>
      {/each}
    {/if}
  {:else if tab === "lists"}
    {#if lists.length === 0}
      <p class={compact ? "px-4 py-6 text-sm text-ink-faint" : "px-6 py-8 text-sm text-ink-faint"}>
        {t("profile.emptyTab.lists")}
      </p>
    {:else}
      {#each lists as list (list.uri)}
        <button
          type="button"
          onclick={() => openList(list)}
          class={cn(
            "flex w-full items-start gap-3 border-b border-line text-left transition-colors hover:bg-panel-2/60",
            compact ? "px-4 py-3" : "px-6 py-4",
          )}
        >
          {#if list.avatar}
            <img
              src={list.avatar}
              alt=""
              loading="lazy"
              decoding="async"
              class="size-9 shrink-0 rounded-lg bg-panel-2 object-cover"
            />
          {:else}
            <span class="grid size-9 shrink-0 place-items-center rounded-lg bg-panel-2 text-xs font-medium text-ink-muted">
              {initial(list.name)}
            </span>
          {/if}
          <span class="min-w-0 flex-1">
            <span class="block truncate text-sm font-medium text-ink">
              {list.name}
            </span>
            {#if list.description}
              <span class="mt-0.5 block line-clamp-2 break-words text-xs leading-relaxed text-ink-muted">
                {list.description}
              </span>
            {/if}
          </span>
          {#if typeof list.listItemCount === "number"}
            <span class="shrink-0 font-mono text-xs tabular-nums text-ink-faint">
              {list.listItemCount}
            </span>
          {/if}
        </button>
      {/each}
    {/if}
  {:else if starterPacks.length === 0}
    <p class={compact ? "px-4 py-6 text-sm text-ink-faint" : "px-6 py-8 text-sm text-ink-faint"}>
      {t("profile.emptyTab.starterPacks")}
    </p>
  {:else}
    {#each starterPacks as pack (pack.uri)}
      <button
        type="button"
        onclick={() => openStarterPack(pack)}
        class={cn(
          "flex w-full items-start gap-3 border-b border-line text-left transition-colors hover:bg-panel-2/60",
          compact ? "px-4 py-3" : "px-6 py-4",
        )}
      >
        <Avatar class="size-9">
          {#if pack.creatorAvatar}
            <AvatarImage src={pack.creatorAvatar} alt="" />
          {/if}
          <AvatarFallback class="bg-brand-soft text-xs font-medium text-brand">
            {initial(pack.name)}
          </AvatarFallback>
        </Avatar>
        <span class="min-w-0 flex-1">
          <span class="block truncate text-sm font-medium text-ink">
            {pack.name}
          </span>
          <span class="block truncate text-xs text-ink-faint">
            @{pack.creatorHandle}
          </span>
          {#if pack.description}
            <span class="mt-0.5 block line-clamp-2 break-words text-xs leading-relaxed text-ink-muted">
              {pack.description}
            </span>
          {/if}
        </span>
        {#if typeof pack.joinedAllTimeCount === "number"}
          <span class="shrink-0 font-mono text-xs tabular-nums text-ink-faint">
            {pack.joinedAllTimeCount}
          </span>
        {/if}
      </button>
    {/each}
  {/if}
</div>
