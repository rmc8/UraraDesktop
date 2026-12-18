import { invoke } from "@tauri-apps/api/core";
import type { WireActorPage } from "$lib/domain/actorModel";
import type { WireTimelinePage } from "$lib/domain/feedWire";

export function searchPosts(
  query: string,
  cursor: string | null,
): Promise<WireTimelinePage> {
  return invoke<WireTimelinePage>("search_posts", { query, cursor });
}

export function searchActors(
  query: string,
  cursor: string | null,
): Promise<WireActorPage> {
  return invoke<WireActorPage>("search_actors", { query, cursor });
}
