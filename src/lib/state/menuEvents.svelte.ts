import { listenMenuEvent, type UnlistenFn } from "$lib/api/menuEvents";
import { isTauriRuntime } from "$lib/state/auth.svelte";
import { openComposer } from "$lib/state/compose.svelte";
import { openSettings } from "$lib/state/settings.svelte";
import { openShortcutsDialog } from "$lib/state/shortcuts.svelte";
import { refreshAllTimelines } from "$lib/state/timeline.svelte";

/** Register native menu event listeners; returns a teardown function. */
export function initMenuEvents(): () => void {
  if (!isTauriRuntime()) return () => {};
  let disposed = false;
  let unlisteners: UnlistenFn[] = [];
  void (async () => {
    try {
      const listeners = await Promise.all([
        listenMenuEvent("menu://compose", () => openComposer()),
        listenMenuEvent("menu://refresh", () => refreshAllTimelines()),
        listenMenuEvent("menu://shortcuts", () => openShortcutsDialog()),
        listenMenuEvent("menu://appearance", () => openSettings("appearance")),
        listenMenuEvent("menu://settings", () => openSettings()),
      ]);
      if (disposed) {
        for (const unlisten of listeners) unlisten();
        return;
      }
      unlisteners = listeners;
    } catch (error) {
      console.warn("failed to register menu listeners", error);
    }
  })();
  return () => {
    disposed = true;
    for (const unlisten of unlisteners) unlisten();
    unlisteners = [];
  };
}
