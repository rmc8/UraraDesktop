import {
  listenTimelinePosts,
  listenTimelineStreamStatus,
  restartFollowingStream as invokeRestartStream,
  startFollowingStream as invokeStartStream,
  stopFollowingStream as invokeStopStream,
  type TimelineStreamStatusPayload,
  type UnlistenFn,
} from "$lib/api/timeline";
import { isTauriRuntime } from "$lib/state/auth.svelte";
import { ingestTimelinePosts } from "$lib/state/timeline.svelte";

export type TimelineStreamStatus =
  | "connecting"
  | "connected"
  | "reconnecting"
  | "disconnected";

const STREAM_STATUSES: readonly TimelineStreamStatus[] = [
  "connecting",
  "connected",
  "reconnecting",
  "disconnected",
];

export const timelineStreamState = $state<{
  status: TimelineStreamStatus;
  host: string;
  followCount: number;
  error: string | null;
}>({
  status: "disconnected",
  host: "jetstream.us-east.bsky.network",
  followCount: 0,
  error: null,
});

export const timelineStreamUi = $state<{ open: boolean }>({ open: false });

export function openTimelineStreamDialog(): void {
  timelineStreamUi.open = true;
}

export function closeTimelineStreamDialog(): void {
  timelineStreamUi.open = false;
}

let streamListener: UnlistenFn | null = null;
let statusListener: UnlistenFn | null = null;
let streamSetup: Promise<void> | null = null;
let streamWanted = false;

function applyStatus(payload: TimelineStreamStatusPayload): void {
  const status = (STREAM_STATUSES as readonly string[]).includes(
    payload.status,
  )
    ? (payload.status as TimelineStreamStatus)
    : "disconnected";
  timelineStreamState.status = status;
  timelineStreamState.host = payload.host;
  timelineStreamState.followCount = payload.followCount;
  timelineStreamState.error = payload.error ?? null;
}

export async function startTimelineStream(): Promise<void> {
  if (!isTauriRuntime() || streamSetup) return;
  streamWanted = true;
  streamSetup = (async () => {
    try {
      const unlistenPosts = await listenTimelinePosts((payload) => {
        ingestTimelinePosts(payload.feed, payload.posts);
      });
      const unlistenStatus = await listenTimelineStreamStatus(applyStatus);
      if (!streamWanted) {
        unlistenPosts();
        unlistenStatus();
        return;
      }
      streamListener = unlistenPosts;
      statusListener = unlistenStatus;
      await invokeStartStream();
    } catch (error) {
      console.error("Failed to start timeline stream", error);
    }
  })();
  await streamSetup;
}

/** Reconnect using the current session's follows, keeping listeners intact. */
export async function reconnectTimelineStream(): Promise<void> {
  if (!isTauriRuntime()) return;
  const wasWanted = streamWanted;
  await startTimelineStream();
  if (!wasWanted) return;
  if (!streamListener) return;
  try {
    await invokeRestartStream();
  } catch (error) {
    console.error("Failed to restart timeline stream", error);
  }
}

export async function restartTimelineStream(): Promise<void> {
  if (!isTauriRuntime() || !streamWanted) return;
  try {
    await invokeRestartStream();
  } catch (error) {
    console.error("Failed to restart timeline stream", error);
  }
}

/** Re-fetch followed accounts by restarting the stream (or reconnecting). */
export async function refreshRealtimeFollows(): Promise<void> {
  await reconnectTimelineStream();
}

export async function disconnectTimelineStream(): Promise<void> {
  await stopTimelineStream();
}

export async function stopTimelineStream(): Promise<void> {
  streamWanted = false;
  const setup = streamSetup;
  streamSetup = null;
  if (setup) await setup;
  streamListener?.();
  streamListener = null;
  statusListener?.();
  statusListener = null;
  timelineStreamState.status = "disconnected";
  timelineStreamState.error = null;
  if (!isTauriRuntime()) return;
  try {
    await invokeStopStream();
  } catch (error) {
    console.error("Failed to stop timeline stream", error);
  }
}
