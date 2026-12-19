import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type { UnlistenFn } from "@tauri-apps/api/event";
import type { WirePost, WireTimelinePage } from "$lib/domain/feedWire";
import type {
  ExploreFeedSummary,
  TimelineFeed,
} from "$lib/domain/timelineFeed";

export interface TimelinePostsEventPayload {
  feed?: string;
  posts: WirePost[];
}

export interface TimelineStreamStatusPayload {
  id: string;
  host: string;
  status: string;
  followCount: number;
  error?: string;
}

export function getTimelinePage(
  feed: TimelineFeed,
  cursor: string | null,
): Promise<WireTimelinePage> {
  return invoke<WireTimelinePage>("get_timeline", { feed, cursor });
}

export function listExploreFeeds(): Promise<ExploreFeedSummary[]> {
  return invoke<ExploreFeedSummary[]>("list_explore_feeds");
}

export function startFollowingStream(): Promise<void> {
  return invoke("start_following_stream");
}

export function stopFollowingStream(): Promise<void> {
  return invoke("stop_following_stream");
}

export function restartFollowingStream(): Promise<void> {
  return invoke("restart_following_stream");
}

export function listenTimelinePosts(
  handler: (payload: TimelinePostsEventPayload) => void,
): Promise<UnlistenFn> {
  return listen<TimelinePostsEventPayload>("timeline-new-posts", (event) =>
    handler(event.payload),
  );
}

export function listenTimelineStreamStatus(
  handler: (payload: TimelineStreamStatusPayload) => void,
): Promise<UnlistenFn> {
  return listen<TimelineStreamStatusPayload>(
    "timeline-stream-status",
    (event) => handler(event.payload),
  );
}
