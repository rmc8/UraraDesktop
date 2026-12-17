<script lang="ts">
  import type { Component } from "svelte";
  import Bell from "@lucide/svelte/icons/bell";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import Globe from "@lucide/svelte/icons/globe";
  import Heart from "@lucide/svelte/icons/heart";
  import House from "@lucide/svelte/icons/house";
  import Image from "@lucide/svelte/icons/image";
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
  import { displayColumnTitle } from "$lib/deckPresentation";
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

  type CatalogCategory = "all" | "decks" | "people" | "feeds" | "lists";

  const categories: { id: CatalogCategory; labelKey: string }[] = [
    { id: "all", labelKey: "deck.categoryAll" },
    { id: "decks", labelKey: "deck.categoryDecks" },
    { id: "people", labelKey: "deck.categoryPeople" },
    { id: "feeds", labelKey: "deck.categoryFeeds" },
    { id: "lists", labelKey: "deck.categoryLists" },
  ];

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
  let category = $state<CatalogCategory>("all");
  let actorInput = $state("");

  const normalizedQuery = $derived(query.trim().toLocaleLowerCase());
  const searching = $derived(normalizedQuery.length > 0);
  const showDecks = $derived(category === "all" || category === "decks");
  const showPeople = $derived(category === "all" || category === "people");
  const showFeeds = $derived(category === "all" || category === "feeds");
  const showLists = $derived(category === "all" || category === "lists");
  const actor = $derived(actorInput.trim());

  function matchesQuery(label: string): boolean {
    if (!normalizedQuery) return true;
    return label.toLocaleLowerCase().includes(normalizedQuery);
  }

  function feedLabel(feed: SavedFeedSummary): string {
    return displayColumnTitle(feed.title) || t("deck.customFeed");
  }

  $effect(() => {
    if (!open || preview) return;
    query = "";
    category = "all";
    actorInput = "";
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
    finish(addColumn("feed", feed.uri, displayColumnTitle(feed.title)));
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

  function addActorProfile() {
    if (!actor) return;
    finish(openProfileColumn(actor));
  }

  function addActorPosts() {
    if (!actor) return;
    finish(addColumn("author", actor, actor));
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
      if (!hasTargetColumn("author", account.did) && matchesQuery(postsLabel)) {
        entries.push({
          key: "author-self",
          label: postsLabel,
          icon: User,
          run: () => addOwnPosts(account.did, postsLabel),
        });
      }
      const mediaLabel = t("deck.myMedia");
      if (!hasColumnKind("media") && matchesQuery(mediaLabel)) {
        entries.push({
          key: "media",
          label: mediaLabel,
          icon: Image,
          run: () => addBuiltIn("media"),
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
      (feed) => !hasFeedColumn(feed.uri) && matchesQuery(feedLabel(feed)),
    ),
  );

  const listEntries = $derived(
    savedLists.items.filter(
      (list) => !hasTargetColumn("list", list.uri) && matchesQuery(list.name),
    ),
  );

  const visibleBasic = $derived(showDecks ? basicEntries : []);
  const visibleFeeds = $derived(showFeeds ? feedEntries : []);
  const visibleLists = $derived(showLists ? listEntries : []);

  const hasNoMatches = $derived(
    searching &&
      category !== "people" &&
      visibleBasic.length === 0 &&
      visibleFeeds.length === 0 &&
      visibleLists.length === 0,
  );
</script>

<Dialog.Root bind:open>
  <Dialog.Content class="sm:max-w-sm">
    <Dialog.Header>
      <Dialog.Title>{t("deck.pickTitle")}</Dialog.Title>
      <Dialog.Description>{t("deck.pickDescription")}</Dialog.Description>
    </Dialog.Header>
    <div class="flex min-w-0 flex-col gap-4">
      <div class="relative min-w-0">
        <SearchIcon
          class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-ink-faint"
          aria-hidden="true"
        />
        <input
          type="search"
          bind:value={query}
          placeholder={t("deck.searchPlaceholder")}
          aria-label={t("deck.searchPlaceholder")}
          class="h-9 w-full min-w-0 rounded-lg border border-line bg-canvas pl-8 pr-3 text-sm text-ink placeholder:text-ink-faint focus:outline-none focus-visible:ring-2 focus-visible:ring-brand/40"
        />
      </div>

      <div class="flex flex-wrap gap-1.5" role="group">
        {#each categories as item (item.id)}
          {@const active = category === item.id}
          <button
            type="button"
            aria-pressed={active}
            onclick={() => (category = item.id)}
            class={[
              "h-7 shrink-0 rounded-lg border px-2.5 text-xs transition-colors",
              active
                ? "border-line bg-panel-2 font-medium text-ink"
                : "border-transparent text-ink-muted hover:bg-panel-2 hover:text-ink",
            ]}
          >
            {t(item.labelKey)}
          </button>
        {/each}
      </div>

      {#if showDecks && visibleBasic.length > 0}
        <div class="flex min-w-0 flex-col gap-1">
          {#each visibleBasic as entry (entry.key)}
            {@const Icon = entry.icon}
            <Button
              variant="ghost"
              onclick={entry.run}
              class="h-9 w-full min-w-0 justify-start gap-2.5 overflow-hidden rounded-lg px-2.5 text-sm font-normal text-ink hover:bg-panel-2"
            >
              <Icon data-icon="inline-start" />
              <span class="min-w-0 flex-1 truncate text-left">
                {entry.label}
              </span>
            </Button>
          {/each}
        </div>
      {/if}

      {#if showPeople}
        <div class="flex min-w-0 flex-col gap-1.5">
          <span class="px-2.5 text-xs text-ink-faint">
            {t("deck.categoryPeople")}
          </span>
          <div class="flex min-w-0 flex-col gap-1.5 px-2.5">
            <input
              type="text"
              bind:value={actorInput}
              placeholder={t("deck.actorPlaceholder")}
              aria-label={t("deck.actorPlaceholder")}
              onkeydown={(event) => {
                if (event.key === "Enter") {
                  event.preventDefault();
                  addActorProfile();
                }
              }}
              class="h-9 w-full min-w-0 rounded-lg border border-line bg-canvas px-3 text-sm text-ink placeholder:text-ink-faint focus:outline-none focus-visible:ring-2 focus-visible:ring-brand/40"
            />
            <div class="flex min-w-0 gap-1.5">
              <Button
                variant="outline"
                size="sm"
                disabled={!actor}
                onclick={addActorProfile}
                class="h-8 min-w-0 flex-1 rounded-lg px-2 text-xs"
              >
                <UserRound data-icon="inline-start" />
                {t("profile.title")}
              </Button>
              <Button
                variant="outline"
                size="sm"
                disabled={!actor}
                onclick={addActorPosts}
                class="h-8 min-w-0 flex-1 rounded-lg px-2 text-xs"
              >
                <User data-icon="inline-start" />
                {t("deck.posts")}
              </Button>
            </div>
          </div>
        </div>
      {/if}

      {#if showFeeds && (!searching || visibleFeeds.length > 0)}
        <div class="flex min-w-0 flex-col gap-1">
          <span class="px-2.5 text-xs text-ink-faint">
            {t("deck.customFeeds")}
          </span>
          {#if savedFeeds.loading && !savedFeeds.loaded}
            <span class="flex items-center gap-2 px-2.5 py-2 text-sm text-ink-faint">
              <LoaderCircle class="animate-spin" />
              {t("deck.loadingFeeds")}
            </span>
          {:else if savedFeeds.error}
            <div class="flex min-w-0 items-center justify-between gap-2 px-2.5 py-1">
              <span class="min-w-0 text-xs leading-relaxed text-ink-faint">
                {t("deck.feedsError")}
              </span>
              <Button
                variant="ghost"
                size="sm"
                class="h-7 shrink-0 rounded-lg px-2 text-xs text-ink-muted hover:text-ink"
                onclick={() => void loadSavedFeeds(true)}
              >
                {t("timeline.retry")}
              </Button>
            </div>
          {:else if visibleFeeds.length === 0}
            <p class="px-2.5 py-2 text-sm text-ink-faint">
              {t("deck.noSavedFeeds")}
            </p>
          {:else}
            <div class="flex max-h-60 min-w-0 flex-col gap-1 overflow-y-auto">
              {#each visibleFeeds as feed (feed.uri)}
                <Button
                  variant="ghost"
                  onclick={() => addFeed(feed)}
                  class="h-9 w-full min-w-0 justify-start gap-2.5 overflow-hidden rounded-lg px-2.5 text-sm font-normal text-ink hover:bg-panel-2"
                >
                  <Layers data-icon="inline-start" />
                  <span class="min-w-0 flex-1 truncate text-left">
                    {feedLabel(feed)}
                  </span>
                </Button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}

      {#if showLists && (!searching || visibleLists.length > 0)}
        <div class="flex min-w-0 flex-col gap-1">
          <span class="px-2.5 text-xs text-ink-faint">
            {t("nav.lists")}
          </span>
          {#if savedLists.loading && !savedLists.loaded}
            <span class="flex items-center gap-2 px-2.5 py-2 text-sm text-ink-faint">
              <LoaderCircle class="animate-spin" />
              {t("deck.loadingLists")}
            </span>
          {:else if savedLists.error}
            <div class="flex min-w-0 items-center justify-between gap-2 px-2.5 py-1">
              <span class="min-w-0 text-xs leading-relaxed text-ink-faint">
                {t("deck.listsError")}
              </span>
              <Button
                variant="ghost"
                size="sm"
                class="h-7 shrink-0 rounded-lg px-2 text-xs text-ink-muted hover:text-ink"
                onclick={() => void loadSavedLists(true)}
              >
                {t("timeline.retry")}
              </Button>
            </div>
          {:else if visibleLists.length === 0}
            <p class="px-2.5 py-2 text-sm text-ink-faint">
              {t("deck.noLists")}
            </p>
          {:else}
            <div class="flex max-h-60 min-w-0 flex-col gap-1 overflow-y-auto">
              {#each visibleLists as list (list.uri)}
                <Button
                  variant="ghost"
                  onclick={() => addList(list)}
                  class="h-9 w-full min-w-0 justify-start gap-2.5 overflow-hidden rounded-lg px-2.5 text-sm font-normal text-ink hover:bg-panel-2"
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
