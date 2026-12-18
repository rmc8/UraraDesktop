import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export interface RecordSummary {
  uri: string;
  cid: string;
  value: unknown;
}

export interface RecordView {
  uri: string;
  cid?: string | null;
  value: unknown;
}

export interface RecordPage {
  records: RecordSummary[];
  cursor?: string | null;
}

export interface ExplorerEvent {
  uri: string;
  did: string;
  collection: string;
  operation: "create" | "update" | "delete" | string;
  rkey: string;
  timeUs?: number | null;
  seq: number;
}

export function exploreRecord(uri: string): Promise<RecordView> {
  return invoke<RecordView>("explore_record", { uri });
}

export function exploreCollection(
  repo: string,
  collection: string,
  cursor: string | null,
): Promise<RecordPage> {
  return invoke<RecordPage>("explore_collection", {
    repo,
    collection,
    cursor,
  });
}

export function startExplorerStream(
  collection: string | null,
  did: string | null,
): Promise<void> {
  return invoke("start_explorer_stream", { collection, did });
}

export function stopExplorerStream(): Promise<void> {
  return invoke("stop_explorer_stream");
}

export function listenExplorerEvents(
  handler: (events: ExplorerEvent[]) => void,
): Promise<UnlistenFn> {
  return listen<ExplorerEvent[]>("explorer-events", (event) =>
    handler(event.payload),
  );
}
