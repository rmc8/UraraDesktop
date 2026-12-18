import { invoke } from "@tauri-apps/api/core";
import type { WireActorPage } from "$lib/domain/actorModel";
import type { FollowTab } from "$lib/domain/followModel";

export function getFollowList(
  tab: FollowTab,
  actor: string,
  cursor: string | null,
): Promise<WireActorPage> {
  const command = tab === "follows" ? "get_follows" : "get_followers";
  return invoke<WireActorPage>(command, { actor, cursor });
}

export function getKnownFollowers(
  actor: string,
  cursor: string | null,
): Promise<WireActorPage> {
  return invoke<WireActorPage>("get_known_followers", { actor, cursor });
}
