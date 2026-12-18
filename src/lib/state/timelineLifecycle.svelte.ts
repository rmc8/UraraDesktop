import { untrack } from "svelte";
import { updateTrayUnread } from "$lib/api/desktop";
import { auth, isAuthInProgress, refreshSession } from "$lib/state/auth.svelte";
import {
  chatUnread,
  clearChat,
  refreshChatUnread,
  syncChatLog,
} from "$lib/state/chat.svelte";
import {
  pollDesktopNotifications,
  resetDesktopNotifications,
} from "$lib/state/desktopNotifications.svelte";
import { clearCompose } from "$lib/state/compose.svelte";
import { deck, removeEphemeralColumns, switchDeckAccount } from "$lib/state/deck.svelte";
import { clearFollowList } from "$lib/state/followList.svelte";
import { clearKnownFollowers } from "$lib/state/knownFollowers.svelte";
import {
  clearNotifications,
  loadNotifications,
  notificationUnread,
  refreshUnreadCount,
} from "$lib/state/notifications.svelte";
import { nav } from "$lib/state/navigation.svelte";
import { clearModeration, loadModerationFilter } from "$lib/state/moderation.svelte";
import { layout } from "$lib/state/layout.svelte";
import { clearPostActions } from "$lib/state/postActions.svelte";
import { clearProfile } from "$lib/state/profile.svelte";
import { clearStandardSiteActions } from "$lib/state/standardSiteActions.svelte";
import { clearSavedFeeds } from "$lib/state/savedFeeds.svelte";
import { clearSavedLists } from "$lib/state/savedLists.svelte";
import {
  clearStarterPack,
  clearStarterPackSearch,
} from "$lib/state/starterPack.svelte";
import { clearExploreFeeds } from "$lib/state/explore.svelte";
import { t } from "$lib/state/i18n.svelte";
import { resetMessagesUi } from "$lib/state/messagesUi.svelte";
import { clearSearch, switchSearchAccount } from "$lib/state/search.svelte";
import {
  clearSettings,
  loadFilterSettings,
  loadNotificationPrefs,
} from "$lib/state/settings.svelte";
import { clearThread } from "$lib/state/thread.svelte";
import { switchThreadMuteAccount } from "$lib/state/threadMute.svelte";
import { clearTranslations } from "$lib/state/translation.svelte";
import { switchScheduledAccount } from "$lib/state/scheduledPosts.svelte";
import {
  clearTimeline,
  hydrateCachedTimelines,
  loadColumnTimeline,
  loadColumnTimelinesIfIdle,
  loadTimeline,
  refreshDueColumns,
  refreshSingleTimelines,
  setTimelineCacheAccount,
  syncDeckColumns,
} from "$lib/state/timeline.svelte";
import {
  restartTimelineStream,
  startTimelineStream,
  stopTimelineStream,
} from "$lib/state/timelineStream.svelte";

const SESSION_REFRESH_INTERVAL_MS = 15 * 60_000;
const REFRESH_INTERVAL_MS = 20_000;
const COLUMN_REFRESH_TICK_MS = 5_000;
const NOTIFICATION_INTERVAL_MS = 10_000;
const CHAT_LOG_INTERVAL_MS = 4_000;

function loadAllFeeds(): void {
  syncDeckColumns(deck.columns);
  void loadTimeline("following");
  void loadTimeline("discover");
  for (const column of deck.columns) {
    void loadColumnTimeline(column.id);
  }
}

/**
 * Wire account changes to timeline loading, stream lifecycle, session refresh,
 * and periodic latest-post polling. Call once from the page's init script so
 * the effects attach to that component.
 */
export function initTimelineLifecycle(preview: boolean): void {
  let loadedSelection: number | null = null;

  $effect(() => {
    if (preview) return;
    const status = auth.status;
    const selection = auth.selection;
    if (status === "ready" && auth.account) {
      if (loadedSelection !== selection) {
        loadedSelection = selection;
        untrack(() => {
          switchDeckAccount(auth.account?.did ?? null);
          clearSavedFeeds();
          clearSavedLists();
          clearNotifications();
          clearChat();
          resetMessagesUi();
          removeEphemeralColumns();
          clearProfile();
          clearFollowList();
          clearKnownFollowers();
          clearSearch();
          switchSearchAccount(auth.account?.did ?? null);
          switchScheduledAccount(auth.account?.did ?? null);
          clearExploreFeeds();
          clearThread();
          switchThreadMuteAccount(auth.account?.did ?? null);
          clearTranslations();
          clearStarterPack();
          clearStarterPackSearch();
          clearCompose();
          clearPostActions();
          clearStandardSiteActions();
          clearSettings();
          clearModeration();
          resetDesktopNotifications();
          clearTimeline();
          setTimelineCacheAccount(auth.account?.did ?? null);
          hydrateCachedTimelines();
          loadAllFeeds();
          void loadNotificationPrefs();
          void loadFilterSettings();
          void loadModerationFilter();
          void refreshUnreadCount();
          void refreshChatUnread();
        });
      }
    } else if (!isAuthInProgress(status)) {
      loadedSelection = null;
      untrack(() => {
        switchDeckAccount(null);
        switchScheduledAccount(null);
        clearSavedFeeds();
        clearSavedLists();
        clearNotifications();
        clearChat();
        resetMessagesUi();
        removeEphemeralColumns();
        clearProfile();
        clearFollowList();
        clearKnownFollowers();
        clearSearch();
        switchSearchAccount(null);
        clearExploreFeeds();
        clearThread();
        clearCompose();
        clearPostActions();
        clearStandardSiteActions();
        clearSettings();
        clearModeration();
        resetDesktopNotifications();
        clearTimeline();
        setTimelineCacheAccount(null);
        switchThreadMuteAccount(null);
        clearStarterPack();
      });
    }
  });

  $effect(() => {
    if (preview) return;
    const columns = deck.columns;
    untrack(() => {
      syncDeckColumns(columns);
      loadColumnTimelinesIfIdle(columns);
    });
  });

  $effect(() => {
    if (preview || auth.status !== "ready") return;
    void startTimelineStream();
    return () => {
      void stopTimelineStream();
    };
  });

  let streamSelection: number | null = null;

  $effect(() => {
    if (preview || auth.status !== "ready") {
      streamSelection = null;
      return;
    }
    const selection = auth.selection;
    if (streamSelection !== null && streamSelection !== selection) {
      void restartTimelineStream();
    }
    streamSelection = selection;
  });

  $effect(() => {
    if (preview || auth.status !== "ready" || !auth.account) return;
    const timer = window.setInterval(() => {
      if (document.visibilityState === "visible") void refreshSession(true);
    }, SESSION_REFRESH_INTERVAL_MS);
    return () => window.clearInterval(timer);
  });

  $effect(() => {
    if (preview || auth.status !== "ready") return;
    const refreshTick = () => {
      if (document.visibilityState !== "visible") return;
      if (layout.mode === "deck") refreshDueColumns();
      else refreshSingleTimelines();
    };
    const interval = window.setInterval(refreshTick, REFRESH_INTERVAL_MS);
    return () => window.clearInterval(interval);
  });

  $effect(() => {
    if (preview || auth.status !== "ready") return;
    const columnTick = () => {
      if (
        document.visibilityState === "visible" &&
        layout.mode === "deck"
      ) {
        refreshDueColumns();
      }
    };
    const interval = window.setInterval(columnTick, COLUMN_REFRESH_TICK_MS);
    return () => window.clearInterval(interval);
  });

  $effect(() => {
    if (preview || auth.status !== "ready") return;
    const mode = layout.mode;
    untrack(() => {
      if (mode === "deck") refreshDueColumns();
      else refreshSingleTimelines();
    });
  });

  $effect(() => {
    if (preview || auth.status !== "ready") return;
    const notificationTick = () => {
      const previous = notificationUnread.count;
      void refreshUnreadCount().then(() => {
        if (
          notificationUnread.count !== previous &&
          nav.view.kind === "notifications"
        ) {
          void loadNotifications(true);
        }
      });
      void pollDesktopNotifications();
    };
    const interval = window.setInterval(
      notificationTick,
      NOTIFICATION_INTERVAL_MS,
    );
    window.addEventListener("focus", notificationTick);
    document.addEventListener("visibilitychange", notificationTick);
    return () => {
      window.clearInterval(interval);
      window.removeEventListener("focus", notificationTick);
      document.removeEventListener("visibilitychange", notificationTick);
    };
  });

  $effect(() => {
    if (preview || auth.status !== "ready") return;
    const chatTick = () => {
      void syncChatLog();
      void refreshChatUnread();
    };
    const interval = window.setInterval(chatTick, CHAT_LOG_INTERVAL_MS);
    window.addEventListener("focus", chatTick);
    document.addEventListener("visibilitychange", chatTick);
    return () => {
      window.clearInterval(interval);
      window.removeEventListener("focus", chatTick);
      document.removeEventListener("visibilitychange", chatTick);
    };
  });

  $effect(() => {
    if (preview) return;
    const notifications = Math.max(0, notificationUnread.count);
    const accepted = Math.max(0, chatUnread.accepted);
    const requests = Math.max(0, chatUnread.requests);
    const total = notifications + accepted + requests;
    const parts: string[] = [];
    if (notifications > 0) {
      parts.push(t("tray.notifications", { count: notifications }));
    }
    if (accepted > 0) parts.push(t("tray.messages", { count: accepted }));
    if (requests > 0) parts.push(t("tray.requests", { count: requests }));
    const tooltip =
      parts.length > 0 ? `Urara (${parts.join(", ")})` : "Urara";
    untrack(() => void updateTrayUnread(total, tooltip));
  });
}
