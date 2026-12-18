import { invoke } from "@tauri-apps/api/core";
import type { WireActorPage } from "$lib/domain/actorModel";
import type { WireTimelinePage } from "$lib/domain/feedWire";

export function getPostLikes(
  uri: string,
  cursor: string | null,
): Promise<WireActorPage> {
  return invoke<WireActorPage>("get_post_likes", { uri, cursor });
}

export function getPostReposts(
  uri: string,
  cursor: string | null,
): Promise<WireActorPage> {
  return invoke<WireActorPage>("get_post_reposts", { uri, cursor });
}

export function getPostQuotes(
  uri: string,
  cursor: string | null,
): Promise<WireTimelinePage> {
  return invoke<WireTimelinePage>("get_post_quotes", { uri, cursor });
}
