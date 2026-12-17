<script lang="ts">
  import type { Component } from "svelte";
  import type { LucideIcon } from "@lucide/svelte";
  import Bell from "@lucide/svelte/icons/bell";
  import Globe from "@lucide/svelte/icons/globe";
  import House from "@lucide/svelte/icons/house";
  import Mail from "@lucide/svelte/icons/mail";
  import Moon from "@lucide/svelte/icons/moon";
  import Pen from "@lucide/svelte/icons/pen";
  import Plus from "@lucide/svelte/icons/plus";
  import Search from "@lucide/svelte/icons/search";
  import Settings2 from "@lucide/svelte/icons/settings-2";
  import Sun from "@lucide/svelte/icons/sun";
  import DeckColumnIcon from "./DeckColumnIcon.svelte";
  import LayoutToggle from "./LayoutToggle.svelte";
  import LoginPanel from "./LoginPanel.svelte";
  import UraraLogo from "./UraraLogo.svelte";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Separator } from "$lib/components/ui/separator";
  import { auth } from "$lib/auth.svelte";
  import { chatUnread } from "$lib/chat.svelte";
  import {
    deck,
    deckUi,
    openDeckAddDialog,
    openDeckManage,
  } from "$lib/deck.svelte";
  import { deckColumnTitle } from "$lib/deckPresentation";
  import { layout } from "$lib/layout.svelte";
  import {
    activePrimaryNav,
    focusDeckColumn,
    openPrimaryView,
    type AppView,
  } from "$lib/navigation.svelte";
  import { notificationUnread } from "$lib/notifications.svelte";
  import { theme, toggleTheme } from "$lib/theme.svelte";
  import {
    i18n,
    localeNames,
    setLocale,
    SUPPORTED_LOCALES,
    t,
    type Locale,
  } from "$lib/i18n.svelte";
  import { cn } from "$lib/utils";

  interface NavItem {
    id: "home" | "search" | "notifications" | "messages";
    labelKey: string;
    icon: LucideIcon | Component<any>;
    view: AppView;
  }

  const navItems: NavItem[] = [
    { id: "home", labelKey: "nav.home", icon: House, view: { kind: "home" } },
    {
      id: "search",
      labelKey: "nav.search",
      icon: Search,
      view: { kind: "search" },
    },
    {
      id: "notifications",
      labelKey: "nav.notifications",
      icon: Bell,
      view: { kind: "notifications" },
    },
    {
      id: "messages",
      labelKey: "nav.messages",
      icon: Mail,
      view: { kind: "messages" },
    },
  ];

  function isActive(item: NavItem): boolean {
    return activePrimaryNav() === item.id;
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
</script>

<aside
  class="flex h-full w-60 shrink-0 flex-col border-r border-line bg-panel px-4 pb-4 pt-5"
>
  <div class="flex items-center gap-3 px-1">
    <UraraLogo class="size-9 shrink-0 text-brand" />
    <div class="text-lg font-semibold">Urara</div>
  </div>

  <Button
    onclick={() => onCompose?.()}
    class="mt-5 h-10 w-full gap-2 rounded-lg px-4 text-sm font-medium"
  >
    <Pen data-icon="inline-start" />
    {t("sidebar.compose")}
  </Button>

  <nav class="mt-5 flex flex-1 flex-col gap-1 overflow-y-auto">
    {#each navItems as item}
      {@const NavIcon = item.icon}
      <Button
        variant="ghost"
        aria-current={isActive(item) ? "page" : undefined}
        onclick={() => openPrimaryView(item.view)}
        class={cn(
          "h-9 w-full justify-start gap-2.5 rounded-lg border border-transparent px-3 text-left text-sm font-normal transition-colors",
          isActive(item)
            ? "border-line bg-panel-2 font-medium text-ink hover:bg-panel-2 hover:text-ink"
            : "text-ink-muted hover:bg-panel-2 hover:text-ink",
        )}
      >
        <span class="relative grid size-4 shrink-0 place-items-center">
          <NavIcon />
        </span>
        <span class="flex-1">{t(item.labelKey)}</span>
        {#if item.id === "notifications" && notificationUnread.count > 0}
          <span class="font-mono text-xs tabular-nums text-ink-muted">
            {notificationUnread.count > 99 ? "99+" : notificationUnread.count}
          </span>
        {:else if item.id === "messages" && chatUnread.accepted + chatUnread.requests > 0}
          <span class="font-mono text-xs tabular-nums text-ink-muted">
            {chatUnread.accepted + chatUnread.requests > 99
              ? "99+"
              : chatUnread.accepted + chatUnread.requests}
          </span>
        {/if}
      </Button>
    {/each}

    {#if layout.mode === "deck"}
      <div class="mt-4 flex flex-col gap-1 border-t border-line pt-3">
        <div class="flex h-8 items-center justify-between pl-3 pr-1">
          <span class="text-xs text-ink-faint">{t("deck.columnsTitle")}</span>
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

        {#each deck.columns as column (column.id)}
          {@const active = deckUi.activeColumnId === column.id}
          <Button
            variant="ghost"
            aria-current={active ? "true" : undefined}
            onclick={() => focusDeckColumn(column.id)}
            class={cn(
              "h-8 w-full justify-start gap-2.5 rounded-lg border border-transparent px-3 text-left text-sm font-normal transition-colors",
              active
                ? "border-line bg-panel-2 font-medium text-ink hover:bg-panel-2 hover:text-ink"
                : "text-ink-muted hover:bg-panel-2 hover:text-ink",
            )}
          >
            <span class="grid size-4 shrink-0 place-items-center">
              <DeckColumnIcon kind={column.kind} />
            </span>
            <span class="min-w-0 flex-1 truncate">
              {deckColumnTitle(column)}
            </span>
          </Button>
        {/each}
      </div>
    {/if}
  </nav>

  <Separator class="mt-4 bg-line" />

  <div class="mt-4 flex flex-col gap-1">
    <Dialog.Root bind:open={accountOpen}>
      <Dialog.Trigger>
        {#snippet child({ props })}
          <button
            {...props}
            type="button"
            aria-label={t("login.title")}
            class="flex w-full cursor-pointer items-center gap-2.5 rounded-xl border border-line bg-panel-2 px-3 py-2 text-left transition-colors hover:border-line-strong hover:bg-panel"
          >
            <Avatar class="size-8">
              {#if auth.account?.avatar}
                <AvatarImage src={auth.account.avatar} alt={accountName} />
              {/if}
              <AvatarFallback class="bg-brand-soft text-xs font-medium text-brand">
                {accountInitial}
              </AvatarFallback>
            </Avatar>
            <div class="min-w-0 flex-1 leading-tight">
              <div class="truncate text-sm font-medium">{accountName}</div>
              <div class="truncate text-xs text-ink-faint">{accountSub}</div>
            </div>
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

    <div class="my-1">
      <LayoutToggle />
    </div>

    <Button
      variant="ghost"
      onclick={toggleTheme}
      class="h-9 w-full justify-between rounded-lg px-3 text-sm font-normal text-ink-muted hover:bg-panel-2 hover:text-ink"
    >
      <span class="flex items-center gap-2.5">
        {#if theme.mode === "dark"}
          <Moon data-icon="inline-start" />
        {:else}
          <Sun data-icon="inline-start" />
        {/if}
        {t("sidebar.appearance")}
      </span>
      <span class="text-xs text-ink-faint">
        {theme.mode === "dark" ? t("theme.dark") : t("theme.light")}
      </span>
    </Button>

    <div
      class="flex h-9 items-center gap-2.5 rounded-lg px-3 text-sm text-ink-muted"
    >
      <Globe />
      <span class="flex-1">{t("sidebar.language")}</span>
      <select
        value={i18n.locale}
        onchange={(event) => setLocale(event.currentTarget.value as Locale)}
        aria-label={t("sidebar.language")}
        class="cursor-pointer rounded-md bg-transparent text-xs text-ink-faint outline-none hover:text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand/55"
      >
        {#each SUPPORTED_LOCALES as locale}
          <option value={locale}>{localeNames[locale]}</option>
        {/each}
      </select>
    </div>
  </div>
</aside>
