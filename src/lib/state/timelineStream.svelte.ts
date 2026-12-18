import type { UnlistenFn } from "@tauri-apps/api/event";
import {
  listenTimelinePosts,
  startFollowingStream as invokeStartStream,
  stopFollowingStream as invokeStopStream,
} from "$lib/api/timeline";
import { isTauriRuntime } from "$lib/state/auth.svelte";
import { ingestTimelinePosts } from "$lib/state/timeline.svelte";

let streamListener: UnlistenFn | null = null;
let streamSetup: Promise<void> | null = null;
let streamWanted = false;

export async function startTimelineStream(): Promise<void> {
  if (!isTauriRuntime() || streamSetup) return;
  streamWanted = true;
  streamSetup = (async () => {
    try {
      const unlisten = await listenTimelinePosts((payload) => {
        ingestTimelinePosts(payload.feed, payload.posts);
      });
      if (!streamWanted) {
        unlisten();
        return;
      }
      streamListener = unlisten;
      await invokeStartStream();
    } catch (error) {
      console.error("Failed to start timeline stream", error);
    }
  })();
  await streamSetup;
}

export async function restartTimelineStream(): Promise<void> {
  await startTimelineStream();
  if (!isTauriRuntime() || !streamListener) return;
  try {
    await invokeStartStream();
  } catch (error) {
    console.error("Failed to restart timeline stream", error);
  }
}

export async function stopTimelineStream(): Promise<void> {
  streamWanted = false;
  const setup = streamSetup;
  streamSetup = null;
  if (setup) await setup;
  streamListener?.();
  streamListener = null;
  if (!isTauriRuntime()) return;
  try {
    await invokeStopStream();
  } catch (error) {
    console.error("Failed to stop timeline stream", error);
  }
}
