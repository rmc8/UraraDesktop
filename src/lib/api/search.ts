import { invoke } from "@tauri-apps/api/core";
import type { WireActorPage } from "$lib/domain/actorModel";
import type { WireTimelinePage } from "$lib/domain/feedWire";
import type { SearchPostsFiltersPayload } from "$lib/domain/searchModel";

export function searchPosts(
  query: string,
  cursor: string | null,
  filters?: SearchPostsFiltersPayload,
): Promise<WireTimelinePage> {
  if (filters && Object.keys(filters).length > 0) {
    return invoke<WireTimelinePage>("search_posts", {
      query,
      cursor,
      filters,
    });
  }
  return invoke<WireTimelinePage>("search_posts", { query, cursor });
}

export function searchActors(
  query: string,
  cursor: string | null,
): Promise<WireActorPage> {
  return invoke<WireActorPage>("search_actors", { query, cursor });
}
