import { invoke } from "@tauri-apps/api/core";

export interface BskyIncident {
  id: string;
  title?: string | null;
  url?: string | null;
}

export interface BskyStatusResponse {
  ok: boolean;
  incident?: BskyIncident | null;
}

export function getBskyStatus(): Promise<BskyStatusResponse> {
  return invoke<BskyStatusResponse>("get_bsky_status");
}
