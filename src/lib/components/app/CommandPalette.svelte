<script lang="ts">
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
  import * as Command from "$lib/components/ui/command";
  import * as Dialog from "$lib/components/ui/dialog";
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
    openAtmosphereView,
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

  interface PaletteCommand {
    id: string;
    label: string;
    group: string;
    icon: LucideIcon;
    keywords?: string;
    run: () => void;
  }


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
        id: "nav-atmosphere",
        label: t("atmosphere.title"),
        group: navigationGroup,
        icon: Compass,
        keywords: "atmosphere apps ecosystem explore",
        run: openAtmosphereView,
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
    const raw = commandPaletteUi.query.trim();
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

  const groupedCommands = $derived.by(() => {
    const groups: { group: string; items: PaletteCommand[] }[] = [];
    for (const command of filteredCommands) {
      const last = groups.at(-1);
      if (last && last.group === command.group) last.items.push(command);
      else groups.push({ group: command.group, items: [command] });
    }
    return groups;
  });


  function execute(command: PaletteCommand) {
    closeCommandPalette();
    command.run();
  }
</script>

<Dialog.Root bind:open={commandPaletteUi.open}>
  <Dialog.Content
    class="top-[18%] translate-y-0 gap-0 overflow-hidden p-0 sm:max-w-lg"
    showCloseButton={false}
  >
    <Command.Root
      shouldFilter={false}
      label={t("palette.placeholder")}
      class="rounded-none bg-transparent"
    >
      <Command.Input
        bind:value={commandPaletteUi.query}
        placeholder={t("palette.placeholder")}
        aria-label={t("palette.placeholder")}
      />
      <Command.List class="max-h-[60vh]">
        {#if filteredCommands.length === 0}
          <Command.Empty>{t("palette.empty")}</Command.Empty>
        {/if}
        {#each groupedCommands as section (section.group)}
          <Command.Group heading={section.group}>
            {#each section.items as command (command.id)}
              {@const Icon = command.icon}
              <Command.Item
                value={command.id}
                onSelect={() => execute(command)}
                class="h-9 gap-2.5 px-2"
              >
                <Icon class="shrink-0 text-ink-faint" aria-hidden="true" />
                <span class="min-w-0 flex-1 truncate">{command.label}</span>
              </Command.Item>
            {/each}
          </Command.Group>
        {/each}
      </Command.List>
    </Command.Root>
  </Dialog.Content>
</Dialog.Root>
