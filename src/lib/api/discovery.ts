import { invoke } from "@tauri-apps/api/core";
import type {
  ActorFeedSummary,
  ActorListSummary,
  CreatedStarterPack,
  FollowStarterPackResult,
  StarterPackDetail,
  StarterPackSummary,
} from "$lib/domain/discoveryModel";

export function getActorFeeds(actor: string): Promise<ActorFeedSummary[]> {
  return invoke<ActorFeedSummary[]>("get_actor_feeds", { actor });
}

export function listActorLists(actor: string): Promise<ActorListSummary[]> {
  return invoke<ActorListSummary[]>("get_actor_lists", { actor });
}

export function getActorStarterPacks(
  actor: string,
): Promise<StarterPackSummary[]> {
  return invoke<StarterPackSummary[]>("get_actor_starter_packs", { actor });
}

export function createStarterPack(
  name: string,
  description: string,
  members: string[],
): Promise<CreatedStarterPack> {
  return invoke<CreatedStarterPack>("create_starter_pack", {
    name,
    description,
    members,
  });
}

export function searchStarterPacks(
  query: string,
): Promise<StarterPackSummary[]> {
  return invoke<StarterPackSummary[]>("search_starter_packs", { query });
}

export function getStarterPack(uri: string): Promise<StarterPackDetail> {
  return invoke<StarterPackDetail>("get_starter_pack", { uri });
}

export function followStarterPack(
  uri: string,
): Promise<FollowStarterPackResult> {
  return invoke<FollowStarterPackResult>("follow_starter_pack", { uri });
}

export function deleteStarterPack(uri: string): Promise<void> {
  return invoke("delete_starter_pack", { uri });
}
