<script lang="ts">
  import { tick } from "svelte";
  import Bell from "@lucide/svelte/icons/bell";
  import CommandIcon from "@lucide/svelte/icons/command";
  import Compass from "@lucide/svelte/icons/compass";
  import EyeOff from "@lucide/svelte/icons/eye-off";
  import Heart from "@lucide/svelte/icons/heart";
  import ListFilter from "@lucide/svelte/icons/list-filter";
  import UserPlus from "@lucide/svelte/icons/user-plus";
  import History from "@lucide/svelte/icons/history";
  import Film from "@lucide/svelte/icons/film";
  import LayoutGrid from "@lucide/svelte/icons/layout-grid";
  import MessageCircle from "@lucide/svelte/icons/message-circle";
  import Monitor from "@lucide/svelte/icons/monitor";
  import Moon from "@lucide/svelte/icons/moon";
  import Pen from "@lucide/svelte/icons/pen";
  import Radio from "@lucide/svelte/icons/radio";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import SearchIcon from "@lucide/svelte/icons/search";
  import Settings from "@lucide/svelte/icons/settings";
  import Sun from "@lucide/svelte/icons/sun";
  import User from "@lucide/svelte/icons/user";
  import type { LucideIcon } from "@lucide/svelte";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { accountList, auth, switchAccount } from "$lib/state/auth.svelte";
  import {
    commandPaletteUi,
    closeCommandPalette,
  } from "$lib/state/commandPalette.svelte";
  import { openComposer } from "$lib/state/compose.svelte";
  import { t } from "$lib/state/i18n.svelte";
  import { layout, setLayout } from "$lib/state/layout.svelte";
  import { localPrefs, setLocalPref } from "$lib/state/localPrefs.svelte";
  import {
    navigate,
    openFeedView,
    openMessagesView,
    openPrimaryView,
    openSearchView,
  } from "$lib/state/navigation.svelte";
  import {
    runColumnSearch,
    runSearch,
    searchHistory,
  } from "$lib/state/search.svelte";
  import { openSettings, type SettingsTab } from "$lib/state/settings.svelte";
  import { reopenOnboarding } from "$lib/state/onboarding.svelte";
  import { openSupportDialog } from "$lib/state/support.svelte";
  import { openLocalFeedBuilder } from "$lib/state/localFeeds.svelte";
  import { openCreateStarterPack } from "$lib/state/starterPack.svelte";
  import { openShortcutsDialog } from "$lib/state/shortcuts.svelte";
  import { singleView } from "$lib/state/singleView.svelte";
  import { setThemePreference } from "$lib/state/theme.svelte";
  import { refreshAllTimelines } from "$lib/state/timeline.svelte";
  import { openTimelineStreamDialog } from "$lib/state/timelineStream.svelte";
  import { cn } from "$lib/domain/utils";

  interface PaletteCommand {
    id: string;
    label: string;
    group: string;
    icon: LucideIcon;
    keywords?: string;
    run: () => void;
  }

  let query = $state("");
  let selected = $state(0);
  let inputEl = $state<HTMLInputElement | null>(null);

  const settingsTabs: { id: SettingsTab; labelKey: string }[] = [
    { id: "notifications", labelKey: "settings.tabs.notifications" },
    { id: "chat", labelKey: "settings.tabs.chat" },
    { id: "post", labelKey: "settings.tabs.post" },
    { id: "appearance", labelKey: "settings.tabs.appearance" },
    { id: "display", labelKey: "settings.tabs.display" },
    { id: "content", labelKey: "settings.tabs.content" },
    { id: "moderation", labelKey: "settings.tabs.moderation" },
    { id: "muted", labelKey: "settings.tabs.muted" },
    { id: "shortcuts", labelKey: "settings.tabs.shortcuts" },
    { id: "account", labelKey: "settings.tabs.account" },
  ];

  function runSearchQuery(value: string) {
    const columnId = openSearchView();
    if (columnId) void runColumnSearch(columnId, value);
    else void runSearch(value);
  }

  const commands = $derived.by((): PaletteCommand[] => {
    const navigationGroup = t("palette.groups.navigation");
    const actionsGroup = t("palette.groups.actions");
    const settingsGroup = t("palette.groups.settings");
    const appearanceGroup = t("palette.groups.appearance");
    const accountsGroup = t("palette.groups.accounts");
    const recentGroup = t("palette.groups.recent");
    const list: PaletteCommand[] = [
      {
        id: "nav-following",
        label: `${t("nav.home")} – ${t("tabs.following")}`,
        group: navigationGroup,
        icon: LayoutGrid,
        keywords: "home following timeline",
        run: () => {
          singleView.feed = "following";
          openPrimaryView({ kind: "home" });
        },
      },
      {
        id: "nav-discover",
        label: `${t("nav.home")} – ${t("tabs.discover")}`,
        group: navigationGroup,
        icon: LayoutGrid,
        keywords: "home discover timeline",
        run: () => {
          singleView.feed = "discover";
          openPrimaryView({ kind: "home" });
        },
      },
      {
        id: "nav-notifications",
        label: t("nav.notifications"),
        group: navigationGroup,
        icon: Bell,
        keywords: "notifications alerts",
        run: () => openPrimaryView({ kind: "notifications" }),
      },
      {
        id: "nav-messages",
        label: t("nav.messages"),
        group: navigationGroup,
        icon: MessageCircle,
        keywords: "messages chat dms",
        run: openMessagesView,
      },
      {
        id: "nav-search",
        label: t("nav.search"),
        group: navigationGroup,
        icon: SearchIcon,
        keywords: "search posts people",
        run: () => {
          openSearchView();
        },
      },
      {
        id: "nav-explore",
        label: t("search.explore"),
        group: navigationGroup,
        icon: Compass,
        keywords: "explore feeds discover",
        run: () => navigate({ kind: "explore" }),
      },
      {
        id: "nav-explorer",
        label: t("explorer.title"),
        group: navigationGroup,
        icon: Compass,
        keywords: "explorer atproto lexicon record jetstream live events",
        run: () => navigate({ kind: "explorer" }),
      },
      {
        id: "nav-videos",
        label: t("deck.videos"),
        group: navigationGroup,
        icon: Film,
        keywords: "videos video feed watch",
        run: () => openFeedView({ kind: "video" }, t("deck.videos")),
      },
      {
        id: "nav-atmosphere",
        label: t("atmosphere.title"),
        group: navigationGroup,
        icon: Compass,
        keywords: "atmosphere apps directory",
        run: () => navigate({ kind: "atmosphere" }),
      },
      {
        id: "action-compose",
        label: t("shortcuts.compose"),
        group: actionsGroup,
        icon: Pen,
        keywords: "compose post new tweet",
        run: openComposer,
      },
      {
        id: "action-refresh",
        label: t("common.refresh"),
        group: actionsGroup,
        icon: RefreshCw,
        keywords: "refresh reload timelines",
        run: refreshAllTimelines,
      },
      {
        id: "action-realtime-listeners",
        label: t("realtime.listenersTitle"),
        group: actionsGroup,
        icon: Radio,
        keywords: "realtime jetstream stream listeners follows live",
        run: openTimelineStreamDialog,
      },
      {
        id: "action-layout",
        label:
          layout.mode === "deck"
            ? `${t("layout.label")}: ${t("layout.single")}`
            : `${t("layout.label")}: ${t("layout.deck")}`,
        group: actionsGroup,
        icon: LayoutGrid,
        keywords: "layout single deck columns",
        run: () => setLayout(layout.mode === "deck" ? "single" : "deck"),
      },
      {
        id: "action-zen",
        label: t("zen.toggle"),
        group: actionsGroup,
        icon: EyeOff,
        keywords: "zen focus hide sidebar",
        run: () => setLocalPref("zenMode", !localPrefs.zenMode),
      },
      {
        id: "action-local-feeds",
        label: t("localFeeds.builderTitle"),
        group: actionsGroup,
        icon: ListFilter,
        keywords: "feed builder local filters custom timeline",
        run: openLocalFeedBuilder,
      },
      {
        id: "action-create-starter-pack",
        label: t("starterPack.createTitle"),
        group: actionsGroup,
        icon: UserPlus,
        keywords: "starter pack create list people",
        run: openCreateStarterPack,
      },
      {
        id: "action-support",
        label: t("support.open"),
        group: actionsGroup,
        icon: Heart,
        keywords: "support tip sponsor donate",
        run: openSupportDialog,
      },
      {
        id: "action-onboarding",
        label: t("onboarding.reopen"),
        group: actionsGroup,
        icon: Monitor,
        keywords: "onboarding guide tour welcome help",
        run: reopenOnboarding,
      },
      {
        id: "action-shortcuts",
        label: t("shortcuts.list"),
        group: actionsGroup,
        icon: CommandIcon,
        keywords: "shortcuts keyboard help",
        run: openShortcutsDialog,
      },
    ];

    for (const tab of settingsTabs) {
      list.push({
        id: `settings-${tab.id}`,
        label: `${t("settings.title")} – ${t(tab.labelKey)}`,
        group: settingsGroup,
        icon: Settings,
        keywords: `settings ${tab.id} preferences`,
        run: () => openSettings(tab.id),
      });
    }

    list.push(
      {
        id: "theme-system",
        label: `${t("theme.mode")}: ${t("theme.system")}`,
        group: appearanceGroup,
        icon: Monitor,
        keywords: "theme appearance system",
        run: () => setThemePreference("system"),
      },
      {
        id: "theme-light",
        label: `${t("theme.mode")}: ${t("theme.light")}`,
        group: appearanceGroup,
        icon: Sun,
        keywords: "theme appearance light",
        run: () => setThemePreference("light"),
      },
      {
        id: "theme-dark",
        label: `${t("theme.mode")}: ${t("theme.dark")}`,
        group: appearanceGroup,
        icon: Moon,
        keywords: "theme appearance dark",
        run: () => setThemePreference("dark"),
      },
    );

    const activeDid = auth.account?.did;
    for (const account of accountList.items) {
      if (account.did === activeDid) continue;
      const name =
        account.displayName?.trim() || account.handle || account.did;
      list.push({
        id: `account-${account.did}`,
        label: `${t("palette.switchAccount")}: ${name}`,
        group: accountsGroup,
        icon: User,
        keywords: `account switch ${account.handle ?? ""}`,
        run: () => {
          void switchAccount(account.did);
        },
      });
    }

    for (const recent of searchHistory.queries.slice(0, 5)) {
      list.push({
        id: `recent-${recent}`,
        label: recent,
        group: recentGroup,
        icon: History,
        keywords: `search recent ${recent}`,
        run: () => runSearchQuery(recent),
      });
    }

    return list;
  });

  const filteredCommands = $derived.by(() => {
    const raw = query.trim();
    const list = [...commands];
    if (
      raw.startsWith("at://") &&
      raw.includes("/app.bsky.graph.starterpack/")
    ) {
      list.unshift({
        id: "open-starter-pack",
        label: `${t("palette.openStarterPack")}: ${raw}`,
        group: t("palette.groups.actions"),
        icon: Compass,
        keywords: raw,
        run: () => navigate({ kind: "starterPack", uri: raw }),
      });
    }
    const needle = raw.toLowerCase();
    if (!needle) return list;
    return list.filter((command) =>
      `${command.label} ${command.group} ${command.keywords ?? ""}`
        .toLowerCase()
        .includes(needle),
    );
  });

  $effect(() => {
    if (!commandPaletteUi.open) return;
    query = "";
    selected = 0;
    void tick().then(() => {
      inputEl?.focus();
      inputEl?.select();
    });
  });

  function execute(command: PaletteCommand) {
    closeCommandPalette();
    command.run();
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      if (filteredCommands.length === 0) return;
      selected = (selected + 1) % filteredCommands.length;
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      if (filteredCommands.length === 0) return;
      selected =
        (selected - 1 + filteredCommands.length) % filteredCommands.length;
    } else if (event.key === "Enter") {
      event.preventDefault();
      const command = filteredCommands[selected];
      if (command) execute(command);
    } else if (event.key === "Escape") {
      event.preventDefault();
      closeCommandPalette();
    }
  }

  function onQueryInput(value: string) {
    query = value;
    selected = 0;
  }
</script>

<Dialog.Root bind:open={commandPaletteUi.open}>
  <Dialog.Content
    class="top-[18%] max-h-[70vh] translate-y-0 gap-0 overflow-hidden p-0 sm:max-w-lg"
    showCloseButton={false}
  >
    <div class="flex items-center gap-2 border-b border-line px-3">
      <SearchIcon class="size-4 shrink-0 text-ink-faint" aria-hidden="true" />
      <Input
        bind:ref={inputEl}
        value={query}
        oninput={(event) => onQueryInput(event.currentTarget.value)}
        onkeydown={handleKeydown}
        placeholder={t("palette.placeholder")}
        aria-label={t("palette.placeholder")}
        role="combobox"
        aria-expanded="true"
        aria-controls="command-palette-list"
        aria-activedescendant={
          filteredCommands[selected]
            ? `command-${filteredCommands[selected].id}`
            : undefined
        }
        class="h-11 flex-1 border-0 bg-transparent px-0 text-sm outline-none ring-0 focus-visible:ring-0"
      />
      <kbd class="keycap shrink-0">esc</kbd>
    </div>

    <div
      id="command-palette-list"
      role="listbox"
      aria-label={t("palette.placeholder")}
      class="flex min-h-0 flex-1 flex-col overflow-y-auto p-1"
    >
      {#if filteredCommands.length === 0}
        <p class="px-3 py-8 text-center text-sm text-ink-faint">
          {t("palette.empty")}
        </p>
      {:else}
        {#each filteredCommands as command, index (command.id)}
          {#if index === 0 ||
            filteredCommands[index - 1]?.group !== command.group}
            <div
              class={cn(
                "px-2 pb-1 text-xs text-ink-faint",
                index === 0 ? "pt-1" : "pt-3",
              )}
            >
              {command.group}
            </div>
          {/if}
          {@const Icon = command.icon}
          <button
            type="button"
            id={`command-${command.id}`}
            role="option"
            aria-selected={index === selected}
            onmouseenter={() => (selected = index)}
            onclick={() => execute(command)}
            class={cn(
              "flex h-9 w-full shrink-0 items-center gap-2.5 rounded-md px-2 text-left text-sm transition-colors",
              index === selected
                ? "bg-panel-2 text-ink"
                : "text-ink-muted hover:bg-panel-2 hover:text-ink",
            )}
          >
            <Icon class="size-4 shrink-0 text-ink-faint" aria-hidden="true" />
            <span class="min-w-0 flex-1 truncate">{command.label}</span>
          </button>
        {/each}
      {/if}
    </div>
  </Dialog.Content>
</Dialog.Root>
