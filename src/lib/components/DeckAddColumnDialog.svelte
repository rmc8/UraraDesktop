<script lang="ts">
  import type { Component } from "svelte";
  import Bell from "@lucide/svelte/icons/bell";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import Globe from "@lucide/svelte/icons/globe";
  import Heart from "@lucide/svelte/icons/heart";
  import House from "@lucide/svelte/icons/house";
  import Layers from "@lucide/svelte/icons/layers";
  import ListIcon from "@lucide/svelte/icons/list";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import Mail from "@lucide/svelte/icons/mail";
  import SearchIcon from "@lucide/svelte/icons/search";
  import User from "@lucide/svelte/icons/user";
  import UserRound from "@lucide/svelte/icons/user-round";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import { auth } from "$lib/auth.svelte";
  import {
    addColumn,
    deckUi,
    hasColumnKind,
    hasFeedColumn,
    hasTargetColumn,
    openProfileColumn,
    type DeckBuiltInKind,
  } from "$lib/deck.svelte";
  import { t } from "$lib/i18n.svelte";
  import {
    loadSavedFeeds,
    savedFeeds,
    type SavedFeedSummary,
  } from "$lib/savedFeeds.svelte";
  import {
    loadSavedLists,
    savedLists,
    type SavedListSummary,
  } from "$lib/savedLists.svelte";

  let {
    open = $bindable(false),
    preview = false,
  }: { open?: boolean; preview?: boolean } = $props();

  interface CatalogEntry {
    key: string;
    label: string;
    icon: Component;
    run: () => void;
  }

  const builtInKinds: {
    kind: DeckBuiltInKind;
    labelKey: string;
    icon: Component;
  }[] = [
    { kind: "following", labelKey: "tabs.following", icon: House },
    { kind: "discover", labelKey: "tabs.discover", icon: Globe },
    { kind: "likes", labelKey: "deck.likes", icon: Heart },
    { kind: "bookmarks", labelKey: "nav.bookmarks", icon: Bookmark },
    { kind: "notifications", labelKey: "nav.notifications", icon: Bell },
    { kind: "search", labelKey: "nav.search", icon: SearchIcon },
    { kind: "messages", labelKey: "nav.messages", icon: Mail },
  ];

  let query = $state("");

  const normalizedQuery = $derived(query.trim().toLocaleLowerCase());
  const searching = $derived(normalizedQuery.length > 0);

  function matchesQuery(label: string): boolean {
    if (!normalizedQuery) return true;
    return label.toLocaleLowerCase().includes(normalizedQuery);
  }

  $effect(() => {
    if (!open || preview) return;
    query = "";
    void loadSavedFeeds();
    void loadSavedLists();
  });

  function finish(id: string | null) {
    if (!id) return;
    deckUi.focusColumnId = id;
    deckUi.activeColumnId = id;
    open = false;
  }

  function addBuiltIn(kind: DeckBuiltInKind) {
    finish(addColumn(kind));
  }

  function addFeed(feed: SavedFeedSummary) {
    finish(addColumn("feed", feed.uri, feed.title));
  }

  function addList(list: SavedListSummary) {
    finish(addColumn("list", list.uri, list.name));
  }

  function addOwnPosts(did: string, label: string) {
    finish(addColumn("author", did, label));
  }

  function openOwnProfile(did: string) {
    finish(openProfileColumn(did));
  }

  const basicEntries = $derived.by(() => {
    const entries: CatalogEntry[] = [];
    for (const item of builtInKinds) {
      if (hasColumnKind(item.kind)) continue;
      const label = t(item.labelKey);
      if (!matchesQuery(label)) continue;
      entries.push({
        key: item.kind,
        label,
        icon: item.icon,
        run: () => addBuiltIn(item.kind),
      });
    }
    const account = auth.account;
    if (account) {
      const postsLabel = t("deck.myPosts");
      if (
        !hasTargetColumn("author", account.did) &&
        matchesQuery(postsLabel)
      ) {
        entries.push({
          key: "author-self",
          label: postsLabel,
          icon: User,
          run: () => addOwnPosts(account.did, postsLabel),
        });
      }
      const profileLabel = t("profile.title");
      if (matchesQuery(profileLabel)) {
        entries.push({
          key: "profile-self",
          label: profileLabel,
          icon: UserRound,
          run: () => openOwnProfile(account.did),
        });
      }
    }
    return entries;
  });

  const feedEntries = $derived(
    savedFeeds.items.filter(
      (feed) => !hasFeedColumn(feed.uri) && matchesQuery(feed.title),
    ),
  );

  const listEntries = $derived(
    savedLists.items.filter(
      (list) => !hasTargetColumn("list", list.uri) && matchesQuery(list.name),
    ),
  );

  const hasNoMatches = $derived(
    searching &&
      basicEntries.length === 0 &&
      feedEntries.length === 0 &&
      listEntries.length === 0,
  );
</script>

<Dialog.Root bind:open>
  <Dialog.Content class="sm:max-w-sm">
    <Dialog.Header>
      <Dialog.Title>{t("deck.pickTitle")}</Dialog.Title>
      <Dialog.Description>{t("deck.pickDescription")}</Dialog.Description>
    </Dialog.Header>
    <div class="flex flex-col gap-4">
      <div class="relative">
        <SearchIcon
          class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-ink-faint"
          aria-hidden="true"
        />
        <input
          type="search"
          bind:value={query}
          placeholder={t("deck.searchPlaceholder")}
          aria-label={t("deck.searchPlaceholder")}
          class="h-9 w-full rounded-lg border border-line bg-canvas pl-8 pr-3 text-sm text-ink placeholder:text-ink-faint focus:outline-none focus-visible:ring-2 focus-visible:ring-brand/40"
        />
      </div>

      {#if basicEntries.length > 0}
        <div class="flex flex-col gap-1">
          {#each basicEntries as entry (entry.key)}
            {@const Icon = entry.icon}
            <Button
              variant="ghost"
              onclick={entry.run}
              class="h-9 w-full min-w-0 justify-start gap-2.5 rounded-lg px-2.5 text-sm font-normal text-ink hover:bg-panel-2"
            >
              <Icon data-icon="inline-start" />
              <span class="min-w-0 flex-1 truncate text-left">
                {entry.label}
              </span>
            </Button>
          {/each}
        </div>
      {/if}

      {#if !searching || feedEntries.length > 0}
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
          {:else if feedEntries.length === 0}
            <p class="px-2.5 py-2 text-sm text-ink-faint">
              {t("deck.noSavedFeeds")}
            </p>
          {:else}
            <div class="flex max-h-60 flex-col gap-1 overflow-y-auto">
              {#each feedEntries as feed (feed.uri)}
                <Button
                  variant="ghost"
                  onclick={() => addFeed(feed)}
                  class="h-9 w-full min-w-0 justify-start gap-2.5 rounded-lg px-2.5 text-sm font-normal text-ink hover:bg-panel-2"
                >
                  <Layers data-icon="inline-start" />
                  <span class="min-w-0 flex-1 truncate text-left">
                    {feed.title}
                  </span>
                </Button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}

      {#if !searching || listEntries.length > 0}
        <div class="flex flex-col gap-1">
          <span class="px-2.5 text-xs text-ink-faint">
            {t("nav.lists")}
          </span>
          {#if savedLists.loading && !savedLists.loaded}
            <span class="flex items-center gap-2 px-2.5 py-2 text-sm text-ink-faint">
              <LoaderCircle class="animate-spin" />
              {t("deck.loadingLists")}
            </span>
          {:else if savedLists.error}
            <div class="flex items-center justify-between gap-2 px-2.5 py-1">
              <span class="text-xs leading-relaxed text-ink-faint">
                {t("deck.listsError")}
              </span>
              <Button
                variant="ghost"
                size="sm"
                class="h-7 rounded-lg px-2 text-xs text-ink-muted hover:text-ink"
                onclick={() => void loadSavedLists(true)}
              >
                {t("timeline.retry")}
              </Button>
            </div>
          {:else if listEntries.length === 0}
            <p class="px-2.5 py-2 text-sm text-ink-faint">
              {t("deck.noLists")}
            </p>
          {:else}
            <div class="flex max-h-60 flex-col gap-1 overflow-y-auto">
              {#each listEntries as list (list.uri)}
                <Button
                  variant="ghost"
                  onclick={() => addList(list)}
                  class="h-9 w-full min-w-0 justify-start gap-2.5 rounded-lg px-2.5 text-sm font-normal text-ink hover:bg-panel-2"
                >
                  <ListIcon data-icon="inline-start" />
                  <span class="min-w-0 flex-1 truncate text-left">
                    {list.name}
                  </span>
                </Button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}

      {#if hasNoMatches}
        <p class="px-2.5 py-2 text-sm text-ink-faint">
          {t("deck.noMatches")}
        </p>
      {/if}
    </div>
  </Dialog.Content>
</Dialog.Root>
