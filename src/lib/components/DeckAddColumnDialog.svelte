<script lang="ts">
  import type { Component } from "svelte";
  import Bell from "@lucide/svelte/icons/bell";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import Globe from "@lucide/svelte/icons/globe";
  import House from "@lucide/svelte/icons/house";
  import Layers from "@lucide/svelte/icons/layers";
  import Mail from "@lucide/svelte/icons/mail";
  import Search from "@lucide/svelte/icons/search";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import {
    addColumn,
    hasColumnKind,
    hasFeedColumn,
    type DeckBuiltInKind,
  } from "$lib/deck.svelte";
  import { deckUi } from "$lib/deck.svelte";
  import { t } from "$lib/i18n.svelte";
  import {
    loadSavedFeeds,
    savedFeeds,
    type SavedFeedSummary,
  } from "$lib/savedFeeds.svelte";

  let {
    open = $bindable(false),
    preview = false,
  }: { open?: boolean; preview?: boolean } = $props();

  const builtInKinds: {
    kind: DeckBuiltInKind;
    labelKey: string;
    icon: Component;
  }[] = [
    { kind: "following", labelKey: "tabs.following", icon: House },
    { kind: "discover", labelKey: "tabs.discover", icon: Globe },
    { kind: "bookmarks", labelKey: "nav.bookmarks", icon: Bookmark },
    { kind: "notifications", labelKey: "nav.notifications", icon: Bell },
    { kind: "search", labelKey: "nav.search", icon: Search },
    { kind: "messages", labelKey: "nav.messages", icon: Mail },
  ];

  const availableBuiltIns = $derived(
    builtInKinds.filter((item) => !hasColumnKind(item.kind)),
  );
  const availableFeeds = $derived(
    savedFeeds.items.filter((feed) => !hasFeedColumn(feed.uri)),
  );

  $effect(() => {
    if (open && !preview) void loadSavedFeeds();
  });

  function addBuiltIn(kind: DeckBuiltInKind) {
    const id = addColumn(kind);
    if (id) {
      deckUi.focusColumnId = id;
      deckUi.activeColumnId = id;
    }
    open = false;
  }

  function addFeed(feed: SavedFeedSummary) {
    const id = addColumn("feed", feed.uri, feed.title);
    if (id) {
      deckUi.focusColumnId = id;
      deckUi.activeColumnId = id;
    }
    open = false;
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class="sm:max-w-sm">
    <Dialog.Header>
      <Dialog.Title>{t("deck.pickTitle")}</Dialog.Title>
      <Dialog.Description>{t("deck.pickDescription")}</Dialog.Description>
    </Dialog.Header>
    <div class="flex flex-col gap-4">
      {#if availableBuiltIns.length > 0}
        <div class="flex flex-col gap-1">
          {#each availableBuiltIns as item (item.kind)}
            {@const Icon = item.icon}
            <Button
              variant="ghost"
              onclick={() => addBuiltIn(item.kind)}
              class="h-9 w-full justify-start gap-2.5 rounded-lg px-2.5 text-sm font-normal text-ink hover:bg-panel-2"
            >
              <Icon data-icon="inline-start" />
              {t(item.labelKey)}
            </Button>
          {/each}
        </div>
      {/if}

      <div class="flex flex-col gap-1">
        <span class="px-2.5 text-xs text-ink-faint">
          {t("deck.customFeeds")}
        </span>
        {#if savedFeeds.loading && !savedFeeds.loaded}
          <span class="flex items-center gap-2 px-2.5 py-2 text-sm text-ink-faint">
            <LoaderCircle class="animate-spin" />
            {t("deck.loadingFeeds")}
          </span>
        {:else if savedFeeds.error}
          <div class="flex items-center justify-between gap-2 px-2.5 py-1">
            <span class="text-xs leading-relaxed text-ink-faint">
              {t("deck.feedsError")}
            </span>
            <Button
              variant="ghost"
              size="sm"
              class="h-7 rounded-lg px-2 text-xs text-ink-muted hover:text-ink"
              onclick={() => void loadSavedFeeds(true)}
            >
              {t("timeline.retry")}
            </Button>
          </div>
        {:else if availableFeeds.length === 0}
          <p class="px-2.5 py-2 text-sm text-ink-faint">
            {t("deck.noSavedFeeds")}
          </p>
        {:else}
          <div class="flex max-h-60 flex-col gap-1 overflow-y-auto">
            {#each availableFeeds as feed (feed.uri)}
              <Button
                variant="ghost"
                onclick={() => addFeed(feed)}
                class="h-9 w-full justify-start gap-2.5 rounded-lg px-2.5 text-sm font-normal text-ink hover:bg-panel-2"
              >
                <Layers data-icon="inline-start" />
                <span class="truncate">{feed.title}</span>
              </Button>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  </Dialog.Content>
</Dialog.Root>
