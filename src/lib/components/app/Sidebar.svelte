<script lang="ts">
  import Compass from "@lucide/svelte/icons/compass";
  import Globe from "@lucide/svelte/icons/globe";
  import GripVertical from "@lucide/svelte/icons/grip-vertical";
  import Monitor from "@lucide/svelte/icons/monitor";
  import Moon from "@lucide/svelte/icons/moon";
  import PanelLeftClose from "@lucide/svelte/icons/panel-left-close";
  import PanelLeftOpen from "@lucide/svelte/icons/panel-left-open";
  import Pen from "@lucide/svelte/icons/pen";
  import Plus from "@lucide/svelte/icons/plus";
  import Settings from "@lucide/svelte/icons/settings";
  import Settings2 from "@lucide/svelte/icons/settings-2";
  import ShieldBan from "@lucide/svelte/icons/shield-ban";
  import Sun from "@lucide/svelte/icons/sun";
  import DeckColumnIcon from "../deck/DeckColumnIcon.svelte";
  import LayoutToggle from "./LayoutToggle.svelte";
  import LoginPanel from "./LoginPanel.svelte";
  import SettingsDialog from "./SettingsDialog.svelte";
  import UraraLogo from "../brand/UraraLogo.svelte";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Select from "$lib/components/ui/select";
  import { Separator } from "$lib/components/ui/separator";
  import { auth } from "$lib/state/auth.svelte";
  import { chatUnread } from "$lib/state/chat.svelte";
  import {
    columnTimelineFeed,
    isDeckFeedColumn,
    type DeckColumn,
  } from "$lib/domain/deckModel";
  import { sameFeed } from "$lib/domain/timelineFeed";
import { deckUi, openDeckAddDialog, openDeckManage } from "$lib/state/deckUi.svelte";
import { deck } from "$lib/state/deck.svelte";
  import {
    sidebarColumnDrag,
    startSidebarColumnDrag,
  } from "$lib/state/deckDrag.svelte";
  import { deckColumnTitle } from "$lib/domain/deckPresentation";
  import { layout } from "$lib/state/layout.svelte";
  import { selectMessagesTab } from "$lib/state/messagesUi.svelte";
  import { openSettings } from "$lib/state/settings.svelte";
  import {
    focusDeckColumn,
    nav,
    openAtmosphereView,
    openPrimaryView,
    selectView,
  } from "$lib/state/navigation.svelte";
  import { notificationUnread } from "$lib/state/notifications.svelte";
  import { sidebar, toggleSidebar } from "$lib/state/sidebar.svelte";
  import { singleView } from "$lib/state/singleView.svelte";
  import { theme } from "$lib/state/theme.svelte";
  import {
    i18n,
    localeNames,
    setLocale,
    SUPPORTED_LOCALES,
    t,
    type Locale,
  } from "$lib/state/i18n.svelte";
  import { sidebarCollapsedFor } from "$lib/domain/responsive";
  import { cn } from "$lib/domain/utils";
  import { viewport } from "$lib/state/viewport.svelte";

  const languageItems = $derived(
    SUPPORTED_LOCALES.map((locale) => ({
      value: locale,
      label: localeNames[locale],
    })),
  );

  function isColumnActive(column: DeckColumn): boolean {
    if (layout.mode === "deck") return deckUi.activeColumnId === column.id;
    if (column.kind === "following" || column.kind === "discover") {
      return nav.view.kind === "home" && singleView.feed === column.kind;
    }
    if (isDeckFeedColumn(column)) {
      const feed = columnTimelineFeed(column);
      return nav.view.kind === "feed" && sameFeed(nav.view.feed, feed);
    }
    if (column.kind === "profile") {
      return nav.view.kind === "profile" && nav.view.actor === column.target;
    }
    if (column.kind === "thread") {
      return nav.view.kind === "thread" && nav.view.uri === column.target;
    }
    return nav.view.kind === column.kind;
  }

  function openSidebarColumn(column: DeckColumn): void {
    if (layout.mode === "deck") {
      focusDeckColumn(column.id);
      return;
    }
    switch (column.kind) {
      case "following":
      case "discover":
        singleView.feed = column.kind;
        selectView({ kind: "home" });
        break;
      case "notifications":
      case "messages":
      case "search":
        selectView({ kind: column.kind });
        break;
      case "profile":
        selectView({ kind: "profile", actor: column.target });
        break;
      case "thread":
        selectView({ kind: "thread", uri: column.target });
        break;
      default:
        if (isDeckFeedColumn(column)) {
          selectView({
            kind: "feed",
            feed: columnTimelineFeed(column),
            title: deckColumnTitle(column),
          });
        }
        break;
    }
  }

  let accountOpen = $state(false);
  let { onCompose }: { onCompose?: () => void } = $props();

  // Close the account dialog after a successful sign-in or account switch so
  // returning from the browser does not leave the modal open.
  let seenSelection = auth.selection;
  $effect(() => {
    const selection = auth.selection;
    if (accountOpen && selection !== seenSelection) {
      accountOpen = false;
    }
    seenSelection = selection;
  });

  const accountName = $derived(
    auth.account?.displayName?.trim() ||
      auth.account?.handle ||
      t("sidebar.guest"),
  );
  const accountSub = $derived(
    auth.account ? `@${auth.account.handle}` : t("sidebar.notConnected"),
  );
  const accountInitial = $derived(accountName.slice(0, 1).toUpperCase() || "U");
  const activeDeckName = $derived(
    deck.workspaces.find(
      (workspace) => workspace.id === deck.activeWorkspaceId,
    )?.name.trim() || t("deck.columnsTitle"),
  );
  const collapsed = $derived(
    sidebarCollapsedFor(sidebar.collapsed, viewport.width),
  );
</script>

{#snippet appearanceIcon()}
  {#if theme.preference === "system"}
    <Monitor />
  {:else if theme.mode === "dark"}
    <Moon />
  {:else}
    <Sun />
  {/if}
{/snippet}

<aside
  class={cn(
    "flex h-full shrink-0 flex-col border-r border-line bg-panel pb-4 pt-5",
    collapsed ? "w-16 px-2" : "w-60 px-4",
  )}
>
  <div
    class={cn(
      "flex items-center",
      collapsed ? "flex-col gap-2" : "gap-3 px-1",
    )}
  >
    <UraraLogo class="size-9 shrink-0 text-brand" />
    {#if !collapsed}
      <div class="min-w-0 flex-1 truncate text-lg font-semibold">Urara</div>
    {/if}
    {#if !viewport.compact}
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={collapsed ? t("sidebar.expand") : t("sidebar.collapse")}
        title={collapsed ? t("sidebar.expand") : t("sidebar.collapse")}
        onclick={toggleSidebar}
        class="size-7 shrink-0 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
      >
        {#if collapsed}
          <PanelLeftOpen />
        {:else}
          <PanelLeftClose />
        {/if}
      </Button>
    {/if}
  </div>

  <Button
    onclick={() => onCompose?.()}
    aria-label={t("sidebar.compose")}
    title={collapsed ? t("sidebar.compose") : undefined}
    class={cn(
      "mt-5 h-10 w-full rounded-lg text-sm font-medium",
      collapsed ? "justify-center px-0" : "gap-2 px-4",
    )}
  >
    {#if collapsed}
      <Pen />
    {:else}
      <Pen data-icon="inline-start" />
      {t("sidebar.compose")}
    {/if}
  </Button>

  <nav
    data-sidebar-nav
    class="mt-5 flex flex-1 flex-col gap-1 overflow-y-auto"
  >
    {#if collapsed}
      <div class="flex flex-col items-center gap-1 pb-1">
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("deck.addColumn")}
          title={t("deck.addColumn")}
          onclick={openDeckAddDialog}
          class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          <Plus />
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("deck.manageTitle")}
          title={t("deck.manageTitle")}
          onclick={openDeckManage}
          class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          <Settings2 />
        </Button>
      </div>
    {:else}
      <div class="flex h-8 items-center justify-between pl-3 pr-1">
        <span class="min-w-0 flex-1 truncate text-xs text-ink-faint">
          {activeDeckName}
        </span>
        <div class="flex items-center gap-0.5">
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("deck.addColumn")}
            title={t("deck.addColumn")}
            onclick={openDeckAddDialog}
            class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
          >
            <Plus />
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("deck.manageTitle")}
            title={t("deck.manageTitle")}
            onclick={openDeckManage}
            class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
          >
            <Settings2 />
          </Button>
        </div>
      </div>
    {/if}

    <div data-deck-list class="relative flex flex-col gap-1">
      {#each deck.columns as column (column.id)}
        {@const active = isColumnActive(column)}
        <div
          data-sidebar-column-id={column.id}
          class={cn(
            "group flex items-center rounded-lg border transition-colors",
            active
              ? "border-line bg-panel-2"
              : "border-transparent hover:bg-panel-2",
            collapsed && "justify-center",
          )}
        >
          {#if !collapsed}
            <button
              type="button"
              aria-label={t("deck.dragColumn")}
              title={t("deck.dragColumn")}
              onpointerdown={(event) =>
                startSidebarColumnDrag(event, column.id)}
              class="ml-1 grid size-6 shrink-0 cursor-grab touch-none place-items-center rounded text-ink-faint opacity-0 transition-[opacity,color] hover:text-ink group-hover:opacity-100 active:cursor-grabbing"
            >
              <GripVertical />
            </button>
          {/if}
          <button
            type="button"
            aria-current={active ? "true" : undefined}
            onclick={() => openSidebarColumn(column)}
            title={collapsed ? deckColumnTitle(column) : undefined}
            class={cn(
              "flex h-9 min-w-0 items-center rounded-lg text-sm transition-colors",
              collapsed
                ? "w-full flex-1 justify-center px-0"
                : "flex-1 gap-2.5 px-3 text-left",
              active
                ? "font-medium text-ink"
                : "font-normal text-ink-muted hover:text-ink",
            )}
          >
            <span class="grid size-4 shrink-0 place-items-center">
              <DeckColumnIcon
                kind={column.kind}
                icon={column.settings?.icon ?? null}
              />
            </span>
            {#if !collapsed}
              <span class="min-w-0 flex-1 truncate">
                {deckColumnTitle(column)}
              </span>
              {#if column.kind === "notifications" && notificationUnread.count > 0}
                <span class="font-mono text-xs tabular-nums text-ink-muted">
                  {notificationUnread.count > 99
                    ? "99+"
                    : notificationUnread.count}
                </span>
              {:else if column.kind === "messages" && chatUnread.accepted > 0}
                <span class="font-mono text-xs tabular-nums text-ink-muted">
                  {chatUnread.accepted > 99 ? "99+" : chatUnread.accepted}
                </span>
              {/if}
            {/if}
          </button>
          {#if column.kind === "messages" && chatUnread.requests > 0 && !collapsed}
            <button
              type="button"
              aria-label={t("messages.tabRequests")}
              title={t("messages.tabRequests")}
              onclick={() => {
                selectMessagesTab("requests");
                openPrimaryView({ kind: "messages" });
              }}
              class="mr-1 grid h-5 min-w-5 shrink-0 place-items-center rounded-md bg-brand-soft px-1 font-mono text-[11px] tabular-nums text-brand transition-colors hover:bg-panel hover:text-ink"
            >
              {chatUnread.requests > 99 ? "99+" : chatUnread.requests}
            </button>
          {/if}
        </div>
      {/each}

      {#if sidebarColumnDrag.dropY !== null}
        <div
          class="pointer-events-none absolute left-2 right-2 z-10 h-0.5 -translate-y-1/2 rounded-full bg-brand"
          style={`top:${sidebarColumnDrag.dropY}px`}
          aria-hidden="true"
        ></div>
      {/if}
    </div>
  </nav>

  <Separator class="mt-4 bg-line" />

  <div class="mt-4 flex flex-col gap-1">
    <Dialog.Root bind:open={accountOpen}>
      <Dialog.Trigger>
        {#snippet child({ props })}
          <button
            {...props}
            type="button"
            aria-label={accountName}
            title={collapsed ? accountName : undefined}
            class={cn(
              "flex w-full cursor-pointer items-center rounded-xl border border-line bg-panel-2 text-left transition-colors hover:border-line-strong hover:bg-panel",
              collapsed ? "justify-center px-0 py-2" : "gap-2.5 px-3 py-2",
            )}
          >
            <Avatar class="size-8">
              {#if auth.account?.avatar}
                <AvatarImage src={auth.account.avatar} alt={accountName} />
              {/if}
              <AvatarFallback class="bg-brand-soft text-xs font-medium text-brand">
                {accountInitial}
              </AvatarFallback>
            </Avatar>
            {#if !collapsed}
              <div class="min-w-0 flex-1 leading-tight">
                <div class="truncate text-sm font-medium">{accountName}</div>
                <div class="truncate text-xs text-ink-faint">{accountSub}</div>
              </div>
            {/if}
          </button>
        {/snippet}
      </Dialog.Trigger>
      <Dialog.Content class="sm:max-w-sm">
        <Dialog.Header>
          <Dialog.Title>{t("login.title")}</Dialog.Title>
        </Dialog.Header>
        <LoginPanel plain />
      </Dialog.Content>
    </Dialog.Root>

    <div class={cn("my-1", collapsed && "flex justify-center")}>
      <LayoutToggle compact={collapsed} />
    </div>

    <Button
      variant="ghost"
      aria-label={t("settings.open")}
      title={collapsed ? t("settings.open") : undefined}
      onclick={() => openSettings()}
      class={cn(
        "h-9 rounded-lg text-sm font-normal text-ink-muted hover:bg-panel-2 hover:text-ink",
        collapsed ? "w-full justify-center px-0" : "w-full justify-start gap-2.5 px-3",
      )}
    >
      <Settings />
      {#if !collapsed}
        <span>{t("settings.open")}</span>
      {/if}
    </Button>

    <Button
      variant="ghost"
      aria-label={t("sidebar.moderation")}
      title={collapsed ? t("sidebar.moderation") : undefined}
      onclick={() => openSettings("moderation")}
      class={cn(
        "h-9 rounded-lg text-sm font-normal text-ink-muted hover:bg-panel-2 hover:text-ink",
        collapsed ? "w-full justify-center px-0" : "w-full justify-start gap-2.5 px-3",
      )}
    >
      <ShieldBan />
      {#if !collapsed}
        <span>{t("sidebar.moderation")}</span>
      {/if}
    </Button>

    <Button
      variant="ghost"
      aria-label={t("atmosphere.title")}
      title={collapsed ? t("atmosphere.title") : undefined}
      onclick={openAtmosphereView}
      class={cn(
        "h-9 rounded-lg text-sm font-normal text-ink-muted hover:bg-panel-2 hover:text-ink",
        collapsed ? "w-full justify-center px-0" : "w-full justify-start gap-2.5 px-3",
      )}
    >
      <Compass />
      {#if !collapsed}
        <span>{t("atmosphere.title")}</span>
      {/if}
    </Button>

    <Button
      variant="ghost"
      aria-label={t("sidebar.appearance")}
      title={collapsed ? t("sidebar.appearance") : undefined}
      onclick={() => openSettings("appearance")}
      class={cn(
        "h-9 rounded-lg text-sm font-normal text-ink-muted hover:bg-panel-2 hover:text-ink",
        collapsed ? "w-full justify-center px-0" : "w-full justify-between px-3",
      )}
    >
      {#if collapsed}
        {@render appearanceIcon()}
      {:else}
        <span class="flex items-center gap-2.5">
          {@render appearanceIcon()}
          {t("sidebar.appearance")}
        </span>
        <span class="text-xs text-ink-faint">
          {theme.preference === "system"
            ? t("theme.system")
            : theme.preference === "dark"
              ? t("theme.dark")
              : t("theme.light")}
        </span>
      {/if}
    </Button>

    {#if !collapsed}
      <div
        class="flex h-9 items-center gap-2.5 rounded-lg px-3 text-sm text-ink-muted"
      >
        <Globe />
        <span class="flex-1">{t("sidebar.language")}</span>
        <Select.Root
          type="single"
          value={i18n.locale}
          items={languageItems}
          onValueChange={(value) => setLocale(value as Locale)}
        >
          <Select.Trigger
            size="sm"
            aria-label={t("sidebar.language")}
            class="border-transparent bg-transparent text-ink-faint hover:text-ink"
          >
            <Select.Value />
          </Select.Trigger>
          <Select.Content>
            <Select.Group>
              {#each SUPPORTED_LOCALES as locale (locale)}
                <Select.Item value={locale} label={localeNames[locale]}>
                  {localeNames[locale]}
                </Select.Item>
              {/each}
            </Select.Group>
          </Select.Content>
        </Select.Root>
      </div>
    {/if}
  </div>
</aside>

<SettingsDialog />
