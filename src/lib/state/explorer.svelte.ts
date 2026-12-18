import {
  exploreCollection,
  exploreRecord,
  listenExplorerEvents,
  startExplorerStream as invokeStartStream,
  stopExplorerStream as invokeStopStream,
  type ExplorerEvent,
  type RecordPage,
  type RecordView,
} from "$lib/api/explorer";
import type { UnlistenFn } from "$lib/api/timeline";
import { isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";

const MAX_EVENTS = 200;

export const explorerState = $state<{
  recordStatus: "idle" | "loading" | "ready" | "error";
  record: RecordView | null;
  recordError: AppError | null;
  collectionStatus: "idle" | "loading" | "ready" | "error";
  page: RecordPage | null;
  collectionError: AppError | null;
  streamRunning: boolean;
  events: ExplorerEvent[];
  streamError: string | null;
}>({
  recordStatus: "idle",
  record: null,
  recordError: null,
  collectionStatus: "idle",
  page: null,
  collectionError: null,
  streamRunning: false,
  events: [],
  streamError: null,
});

let recordToken = 0;
let collectionToken = 0;
let streamListener: UnlistenFn | null = null;

export async function lookupRecord(uri: string): Promise<void> {
  if (!isTauriRuntime()) return;
  const trimmed = uri.trim();
  const token = ++recordToken;
  if (!trimmed) {
    explorerState.record = null;
    explorerState.recordStatus = "idle";
    explorerState.recordError = null;
    return;
  }
  explorerState.recordStatus = "loading";
  explorerState.recordError = null;
  try {
    const record = await exploreRecord(trimmed);
    if (token !== recordToken) return;
    explorerState.record = record;
    explorerState.recordStatus = "ready";
  } catch (error) {
    if (token !== recordToken) return;
    explorerState.recordError = toAppError(error, "explorer");
    explorerState.recordStatus = "error";
  }
}

export async function lookupCollection(
  repo: string,
  collection: string,
  cursor: string | null = null,
): Promise<void> {
  if (!isTauriRuntime()) return;
  const token = ++collectionToken;
  explorerState.collectionStatus = "loading";
  explorerState.collectionError = null;
  try {
    const page = await exploreCollection(
      repo.trim(),
      collection.trim(),
      cursor,
    );
    if (token !== collectionToken) return;
    if (cursor && explorerState.page) {
      const existing = new Set(
        explorerState.page.records.map((record) => record.uri),
      );
      explorerState.page = {
        records: [
          ...explorerState.page.records,
          ...page.records.filter((record) => !existing.has(record.uri)),
        ],
        cursor: page.cursor ?? null,
      };
    } else {
      explorerState.page = page;
    }
    explorerState.collectionStatus = "ready";
  } catch (error) {
    if (token !== collectionToken) return;
    explorerState.collectionError = toAppError(error, "explorer");
    explorerState.collectionStatus = "error";
  }
}

export async function startExplorerStream(
  collection: string,
  did: string,
): Promise<void> {
  if (!isTauriRuntime()) return;
  explorerState.streamError = null;
  explorerState.events = [];
  try {
    if (!streamListener) {
      streamListener = await listenExplorerEvents((events) => {
        const next = [...events, ...explorerState.events];
        explorerState.events = next.slice(0, MAX_EVENTS);
      });
    }
    await invokeStartStream(
      collection.trim() || null,
      did.trim() || null,
    );
    explorerState.streamRunning = true;
  } catch (error) {
    explorerState.streamError = toAppError(error, "explorer").detail ?? "";
    explorerState.streamRunning = false;
  }
}

export async function stopExplorerStream(): Promise<void> {
  explorerState.streamRunning = false;
  if (!isTauriRuntime()) return;
  try {
    await invokeStopStream();
  } catch {
    // Stream may already be stopped.
  }
}

export function clearExplorerEvents(): void {
  explorerState.events = [];
}

export async function disposeExplorerStream(): Promise<void> {
  await stopExplorerStream();
  streamListener?.();
  streamListener = null;
}
