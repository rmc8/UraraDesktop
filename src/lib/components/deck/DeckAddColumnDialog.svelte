<script lang="ts">
  import type { Component } from "svelte";
  import Bell from "@lucide/svelte/icons/bell";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import Check from "@lucide/svelte/icons/check";
  import Globe from "@lucide/svelte/icons/globe";
  import Heart from "@lucide/svelte/icons/heart";
  import House from "@lucide/svelte/icons/house";
  import Image from "@lucide/svelte/icons/image";
  import Film from "@lucide/svelte/icons/film";
  import Layers from "@lucide/svelte/icons/layers";
  import ListIcon from "@lucide/svelte/icons/list";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import Mail from "@lucide/svelte/icons/mail";
  import MessageCircle from "@lucide/svelte/icons/message-circle";
  import Plus from "@lucide/svelte/icons/plus";
  import Repeat from "@lucide/svelte/icons/repeat";
  import SearchIcon from "@lucide/svelte/icons/search";
  import User from "@lucide/svelte/icons/user";
  import UserRound from "@lucide/svelte/icons/user-round";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import { auth } from "$lib/state/auth.svelte";
  import { type DeckBuiltInKind, type DeckTargetFeedKind } from "$lib/domain/deckModel";
import { deckUi } from "$lib/state/deckUi.svelte";
import { addColumn, deck, hasColumnKind, hasFeedColumn, hasTargetColumn, openProfileColumn } from "$lib/state/deck.svelte";
  import { displayColumnTitle } from "$lib/domain/deckPresentation";
  import { settingsDialogClass } from "$lib/domain/dialogSize";
  import { t } from "$lib/state/i18n.svelte";
  import {
    loadSavedFeeds,
    savedFeeds,
  } from "$lib/state/savedFeeds.svelte";
  import type {
    SavedFeedSummary,
    SavedListSummary,
  } from "$lib/domain/savedModel";
  import {
    loadSavedLists,
    savedLists,
  } from "$lib/state/savedLists.svelte";

  let {
    open = $bindable(false),
    preview = false,
  }: { open?: boolean; preview?: boolean } = $props();

  interface CatalogEntry {
    key: string;
    label: string;
    icon: Component;
    run: () => void;
    added: boolean;
  }

  type CatalogCategory = "all" | "decks" | "people" | "feeds" | "lists";

  type ActorMode =
    | "profile"
    | "posts"
    | "media"
    | "replies"
    | "reposts"
    | "likes";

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
    { kind: "videos", labelKey: "deck.videos", icon: Film },
    { kind: "bookmarks", labelKey: "nav.bookmarks", icon: Bookmark },
    { kind: "notifications", labelKey: "nav.notifications", icon: Bell },
    { kind: "search", labelKey: "nav.search", icon: SearchIcon },
    { kind: "messages", labelKey: "nav.messages", icon: Mail },
  ];

  const peopleActions: {
    mode: ActorMode;
    labelKey: string;
    icon: Component;
    targetKind: DeckTargetFeedKind | null;
  }[] = [
    {
      mode: "profile",
      labelKey: "deck.addProfileColumn",
      icon: UserRound,
      targetKind: null,
    },
    {
      mode: "posts",
      labelKey: "deck.addPostsColumn",
      icon: User,
      targetKind: "author",
    },
    {
      mode: "media",
      labelKey: "deck.addMediaColumn",
      icon: Image,
      targetKind: "author-media",
    },
    {
      mode: "replies",
      labelKey: "deck.addRepliesColumn",
      icon: MessageCircle,
      targetKind: "author-replies",
    },
    {
      mode: "reposts",
      labelKey: "deck.addRepostsColumn",
      icon: Repeat,
      targetKind: "author-reposts",
    },
    {
      mode: "likes",
      labelKey: "deck.addLikesColumn",
      icon: Heart,
      targetKind: "author-likes",
    },
  ];

  let query = $state("");
  let category = $state<CatalogCategory>("all");
  let actorInput = $state("");
  let actorMode = $state<ActorMode | null>(null);
  let actorField = $state<HTMLInputElement | null>(null);

  const normalizedQuery = $derived(query.trim().toLocaleLowerCase());
  const searching = $derived(normalizedQuery.length > 0);
  const showDecks = $derived(category === "all" || category === "decks");
  const showPeople = $derived(category === "all" || category === "people");
  const showFeeds = $derived(category === "all" || category === "feeds");
  const showLists = $derived(category === "all" || category === "lists");
  const actor = $derived(actorInput.trim());
  const actorTargetKind = $derived(
    peopleActions.find((action) => action.mode === actorMode)?.targetKind ??
      null,
  );
  const actorAlreadyAdded = $derived(
    Boolean(actor) &&
      actorTargetKind !== null &&
      hasTargetColumn(actorTargetKind, actor),
  );
  const canConfirmActor = $derived(
    Boolean(actor) && (actorMode === "profile" || !actorAlreadyAdded),
  );

  function matchesQuery(label: string, extra = ""): boolean {
    if (!normalizedQuery) return true;
    return `${label} ${extra}`.toLocaleLowerCase().includes(normalizedQuery);
  }

  function feedLabel(feed: SavedFeedSummary): string {
    return displayColumnTitle(feed.title) || t("deck.customFeed");
  }

  function feedSubtitle(feed: SavedFeedSummary): string {
    const handle = feed.creatorHandle?.trim();
    return handle ? `@${handle}` : "";
  }

  function feedSearchText(feed: SavedFeedSummary): string {
    return `${feedSubtitle(feed)} ${feed.description?.trim() ?? ""}`;
  }

  function listSubtitle(list: SavedListSummary): string {
    const handle = list.creatorHandle?.trim();
    return handle ? `@${handle}` : "";
  }

  function listSearchText(list: SavedListSummary): string {
    return `${listSubtitle(list)} ${list.description?.trim() ?? ""}`;
  }

  function actorModeLabel(mode: ActorMode): string {
    const key =
      peopleActions.find((action) => action.mode === mode)?.labelKey ??
      "deck.addProfileColumn";
    return t(key);
  }

  $effect(() => {
    if (!open || preview) return;
    query = "";
    category = "all";
    actorInput = "";
    actorMode = null;
    void loadSavedFeeds();
    void loadSavedLists();
  });

  $effect(() => {
    if (!actorMode || !actorField) return;
    actorField.focus();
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

  function chooseActorMode(mode: ActorMode) {
    actorMode = actorMode === mode ? null : mode;
  }

  function confirmActor() {
    if (!canConfirmActor || !actorMode) return;
    switch (actorMode) {
      case "profile":
        finish(openProfileColumn(actor));
        return;
      case "posts":
        finish(addColumn("author", actor, `${t("deck.posts")} (${actor})`));
        return;
      case "media":
        finish(
          addColumn("author-media", actor, `${t("deck.myMedia")} (${actor})`),
        );
        return;
      case "replies":
        finish(
          addColumn("author-replies", actor, `${t("deck.replies")} (${actor})`),
        );
        return;
      case "reposts":
        finish(
          addColumn("author-reposts", actor, `${t("deck.reposts")} (${actor})`),
        );
        return;
      case "likes":
        finish(addColumn("author-likes", actor, `${t("deck.likes")} (${actor})`));
        return;
    }
  }

  const basicEntries = $derived.by(() => {
    const entries: CatalogEntry[] = [];
    for (const item of builtInKinds) {
      const label = t(item.labelKey);
      if (!matchesQuery(label)) continue;
      entries.push({
        key: item.kind,
        label,
        icon: item.icon,
        added: hasColumnKind(item.kind),
        run: () => addBuiltIn(item.kind),
      });
    }
    const account = auth.account;
    if (account) {
      const postsLabel = t("deck.myPosts");
      if (matchesQuery(postsLabel)) {
        entries.push({
          key: "author-self",
          label: postsLabel,
          icon: User,
          added: hasTargetColumn("author", account.did),
          run: () => addOwnPosts(account.did, postsLabel),
        });
      }
      const mediaLabel = t("deck.myMedia");
      if (matchesQuery(mediaLabel)) {
        entries.push({
          key: "media",
          label: mediaLabel,
          icon: Image,
          added: hasColumnKind("media"),
          run: () => addBuiltIn("media"),
        });
      }
      const repliesLabel = t("deck.replies");
      if (matchesQuery(repliesLabel)) {
        entries.push({
          key: "replies",
          label: repliesLabel,
          icon: MessageCircle,
          added: hasColumnKind("replies"),
          run: () => addBuiltIn("replies"),
        });
      }
      const repostsLabel = t("deck.reposts");
      if (matchesQuery(repostsLabel)) {
        entries.push({
          key: "reposts",
          label: repostsLabel,
          icon: Repeat,
          added: hasColumnKind("reposts"),
          run: () => addBuiltIn("reposts"),
        });
      }
      const profileLabel = t("profile.title");
      if (matchesQuery(profileLabel)) {
        const profileAdded = deck.columns.some(
          (column) =>
            column.kind === "profile" && column.target === account.did,
        );
        entries.push({
          key: "profile-self",
          label: profileLabel,
          icon: UserRound,
          added: profileAdded,
          run: () => openOwnProfile(account.did),
        });
      }
    }
    return entries;
  });

  const feedEntries = $derived(
    savedFeeds.items.filter((feed) =>
      matchesQuery(feedLabel(feed), feedSearchText(feed)),
    ),
  );

  const listEntries = $derived(
    savedLists.items.filter((list) => matchesQuery(list.name, listSearchText(list))),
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

{#snippet catalogRow(
  label: string,
  icon: Component,
  run: () => void,
  added: boolean,
  subtitle = "",
  avatar: string | null | undefined = null,
)}
  {@const Icon = icon}
  <button
    type="button"
    onclick={run}
    disabled={added}
    title={added ? t("deck.added") : undefined}
    class={[
      "flex min-h-12 w-full min-w-0 items-center gap-2.5 rounded-lg border border-line bg-panel px-2.5 py-1.5 text-left transition-colors",
      added ? "cursor-default opacity-60" : "hover:bg-panel-2",
    ]}
  >
    <span
      class="grid size-8 shrink-0 place-items-center overflow-hidden rounded-full bg-panel-2 text-ink-muted"
      aria-hidden="true"
    >
      {#if avatar}
        <img src={avatar} alt="" loading="lazy" class="size-full object-cover" />
      {:else}
        <Icon />
      {/if}
    </span>
    <span class="min-w-0 flex-1">
      <span class="block truncate text-sm text-ink">{label}</span>
      {#if subtitle}
        <span class="block truncate text-xs text-ink-faint">{subtitle}</span>
      {/if}
    </span>
    {#if added}
      <Check class="shrink-0 text-ink-muted" aria-hidden="true" />
    {:else}
      <Plus class="shrink-0 text-ink-faint" aria-hidden="true" />
    {/if}
  </button>
{/snippet}

<Dialog.Root bind:open>
  <Dialog.Content class={settingsDialogClass("large")}>
    <Dialog.Header>
      <Dialog.Title>{t("deck.pickTitle")}</Dialog.Title>
      <Dialog.Description>{t("deck.pickDescription")}</Dialog.Description>
    </Dialog.Header>
    <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-3">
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

      <div class="flex min-h-0 min-w-0 flex-1 flex-col gap-4 overflow-y-auto pr-1">
        {#if showDecks && (!searching || visibleBasic.length > 0)}
          <section class="flex min-w-0 shrink-0 flex-col gap-1.5">
            <h3 class="flex items-center gap-1.5 px-1 text-xs text-ink-faint">
              <span>{t("deck.categoryDecks")}</span>
              <span class="font-mono tabular-nums">
                {visibleBasic.length}
              </span>
            </h3>
            <div class="grid min-w-0 grid-cols-1 gap-1.5 sm:grid-cols-2 xl:grid-cols-3">
              {#each visibleBasic as entry (entry.key)}
                {@render catalogRow(
                  entry.label,
                  entry.icon,
                  entry.run,
                  entry.added,
                )}
              {/each}
            </div>
          </section>
        {/if}

        {#if showPeople && (!searching || category === "people")}
          <section class="flex min-w-0 shrink-0 flex-col gap-1.5">
            <h3 class="px-1 text-xs text-ink-faint">
              {t("deck.categoryPeople")}
            </h3>
            <div class="grid min-w-0 grid-cols-1 gap-1.5 sm:grid-cols-2 xl:grid-cols-3">
              {#each peopleActions as action (action.mode)}
                {@render catalogRow(
                  t(action.labelKey),
                  action.icon,
                  () => chooseActorMode(action.mode),
                  false,
                )}
              {/each}
            </div>
            {#if actorMode}
              <div
                class="flex min-w-0 flex-col gap-1.5 rounded-lg border border-line bg-panel px-2.5 py-2"
              >
                <label for="deck-actor-input" class="text-xs text-ink-muted">
                  {actorModeLabel(actorMode)}
                </label>
                <div class="flex min-w-0 gap-1.5">
                  <input
                    id="deck-actor-input"
                    type="text"
                    bind:this={actorField}
                    bind:value={actorInput}
                    placeholder={t("deck.actorPlaceholder")}
                    onkeydown={(event) => {
                      if (event.key === "Enter") {
                        event.preventDefault();
                        confirmActor();
                      } else if (event.key === "Escape") {
                        actorMode = null;
                      }
                    }}
                    class="h-9 min-w-0 flex-1 rounded-lg border border-line bg-canvas px-3 text-sm text-ink placeholder:text-ink-faint focus:outline-none focus-visible:ring-2 focus-visible:ring-brand/40"
                  />
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={!canConfirmActor}
                    onclick={confirmActor}
                    class="h-9 shrink-0 rounded-lg px-3 text-xs"
                  >
                    {t("deck.addColumn")}
                  </Button>
                </div>
              </div>
            {/if}
          </section>
        {/if}

        {#if showFeeds && (!searching || visibleFeeds.length > 0)}
          <section class="flex min-w-0 shrink-0 flex-col gap-1.5">
            <h3 class="flex items-center gap-1.5 px-1 text-xs text-ink-faint">
              <span>{t("deck.customFeeds")}</span>
              {#if savedFeeds.loaded}
                <span class="font-mono tabular-nums">
                  {visibleFeeds.length}
                </span>
              {/if}
            </h3>
            {#if savedFeeds.loading && !savedFeeds.loaded}
              <span
                class="flex items-center gap-2 px-1 py-2 text-sm text-ink-faint"
              >
                <LoaderCircle class="animate-spin" />
                {t("deck.loadingFeeds")}
              </span>
            {:else if savedFeeds.error}
              <div class="flex min-w-0 items-center justify-between gap-2 px-1 py-1">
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
              <p class="px-1 py-2 text-sm text-ink-faint">
                {t("deck.noSavedFeeds")}
              </p>
            {:else}
              <div class="grid min-w-0 grid-cols-1 gap-1.5 sm:grid-cols-2 xl:grid-cols-3">
                {#each visibleFeeds as feed (feed.uri)}
                  {@render catalogRow(
                    feedLabel(feed),
                    Layers,
                    () => addFeed(feed),
                    hasFeedColumn(feed.uri),
                    feedSubtitle(feed),
                    feed.avatar,
                  )}
                {/each}
              </div>
            {/if}
          </section>
        {/if}

        {#if showLists && (!searching || visibleLists.length > 0)}
          <section class="flex min-w-0 shrink-0 flex-col gap-1.5">
            <h3 class="flex items-center gap-1.5 px-1 text-xs text-ink-faint">
              <span>{t("nav.lists")}</span>
              {#if savedLists.loaded}
                <span class="font-mono tabular-nums">
                  {visibleLists.length}
                </span>
              {/if}
            </h3>
            {#if savedLists.loading && !savedLists.loaded}
              <span
                class="flex items-center gap-2 px-1 py-2 text-sm text-ink-faint"
              >
                <LoaderCircle class="animate-spin" />
                {t("deck.loadingLists")}
              </span>
            {:else if savedLists.error}
              <div class="flex min-w-0 items-center justify-between gap-2 px-1 py-1">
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
              <p class="px-1 py-2 text-sm text-ink-faint">
                {t("deck.noLists")}
              </p>
            {:else}
              <div class="grid min-w-0 grid-cols-1 gap-1.5 sm:grid-cols-2 xl:grid-cols-3">
                {#each visibleLists as list (list.uri)}
                  {@render catalogRow(
                    list.name,
                    ListIcon,
                    () => addList(list),
                    hasTargetColumn("list", list.uri),
                    listSubtitle(list),
                    list.avatar,
                  )}
                {/each}
              </div>
            {/if}
          </section>
        {/if}

        {#if hasNoMatches}
          <p class="shrink-0 px-1 py-2 text-sm text-ink-faint">
            {t("deck.noMatches")}
          </p>
        {/if}
      </div>
    </div>
  </Dialog.Content>
</Dialog.Root>
