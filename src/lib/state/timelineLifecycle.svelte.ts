import { untrack } from "svelte";
import { auth, isAuthInProgress, refreshSession } from "$lib/state/auth.svelte";
import { clearChat, refreshChatUnread } from "$lib/state/chat.svelte";
import { clearCompose } from "$lib/state/compose.svelte";
import { deck, removeEphemeralColumns, switchDeckAccount } from "$lib/state/deck.svelte";
import { clearFollowList } from "$lib/state/followList.svelte";
import {
  clearNotifications,
  refreshUnreadCount,
} from "$lib/state/notifications.svelte";
import { clearPostActions } from "$lib/state/postActions.svelte";
import { clearProfile } from "$lib/state/profile.svelte";
import { clearStandardSiteActions } from "$lib/state/standardSiteActions.svelte";
import { clearSavedFeeds } from "$lib/state/savedFeeds.svelte";
import { clearSavedLists } from "$lib/state/savedLists.svelte";
import { clearSearch } from "$lib/state/search.svelte";
import { clearThread } from "$lib/state/thread.svelte";
import {
  clearTimeline,
  loadColumnTimeline,
  loadColumnTimelinesIfIdle,
  loadTimeline,
  refreshAllTimelines,
  syncDeckColumns,
} from "$lib/state/timeline.svelte";
import {
  restartTimelineStream,
  startTimelineStream,
  stopTimelineStream,
} from "$lib/state/timelineStream.svelte";

const SESSION_REFRESH_INTERVAL_MS = 15 * 60_000;
const REFRESH_INTERVAL_MS = 20_000;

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
          removeEphemeralColumns();
          clearProfile();
          clearFollowList();
          clearSearch();
          clearThread();
          clearCompose();
          clearPostActions();
          clearStandardSiteActions();
          clearTimeline();
          loadAllFeeds();
          void refreshUnreadCount();
          void refreshChatUnread();
        });
      }
    } else if (!isAuthInProgress(status)) {
      loadedSelection = null;
      untrack(() => {
        switchDeckAccount(null);
        clearSavedFeeds();
        clearSavedLists();
        clearNotifications();
        clearChat();
        removeEphemeralColumns();
        clearProfile();
        clearFollowList();
        clearSearch();
        clearThread();
        clearCompose();
        clearPostActions();
        clearStandardSiteActions();
        clearTimeline();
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
    const refreshVisible = () => {
      if (document.visibilityState === "visible") {
        refreshAllTimelines();
        void refreshUnreadCount();
        void refreshChatUnread();
      }
    };
    const interval = window.setInterval(refreshVisible, REFRESH_INTERVAL_MS);
    window.addEventListener("focus", refreshVisible);
    document.addEventListener("visibilitychange", refreshVisible);
    return () => {
      window.clearInterval(interval);
      window.removeEventListener("focus", refreshVisible);
      document.removeEventListener("visibilitychange", refreshVisible);
    };
  });
}
