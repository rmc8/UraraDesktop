import { invoke } from "@tauri-apps/api/core";
import type {
  BlockedActor,
  LabelerSummary,
  ModerationActor,
  ModerationListSummary,
} from "$lib/domain/moderationModel";

export function listMutes(): Promise<ModerationActor[]> {
  return invoke<ModerationActor[]>("list_mutes");
}

export function listBlocks(): Promise<BlockedActor[]> {
  return invoke<BlockedActor[]>("list_blocks");
}

export function muteActor(actor: string): Promise<void> {
  return invoke("mute_actor", { actor });
}

export function unmuteActor(actor: string): Promise<void> {
  return invoke("unmute_actor", { actor });
}

export function blockActor(did: string): Promise<string> {
  return invoke<string>("block_actor", { did });
}

export function unblockActor(blockUri: string): Promise<void> {
  return invoke("unblock_actor", { blockUri });
}

export function listSubscribedLabelers(): Promise<LabelerSummary[]> {
  return invoke<LabelerSummary[]>("list_subscribed_labelers");
}

export function subscribeLabeler(
  input: string,
): Promise<LabelerSummary[]> {
  return invoke<LabelerSummary[]>("subscribe_labeler", { input });
}

export function unsubscribeLabeler(did: string): Promise<LabelerSummary[]> {
  return invoke<LabelerSummary[]>("unsubscribe_labeler", { did });
}

export interface ReportInput {
  subjectType: "post" | "actor";
  uri?: string;
  cid?: string;
  did?: string;
  reasonType: string;
  reason?: string;
}

export function createReport(input: ReportInput): Promise<number> {
  return invoke<number>("create_report", { input });
}

export function listModerationLists(): Promise<ModerationListSummary[]> {
  return invoke<ModerationListSummary[]>("get_moderation_lists");
}

export function muteModerationList(list: string): Promise<void> {
  return invoke("mute_moderation_list", { list });
}

export function unmuteModerationList(list: string): Promise<void> {
  return invoke("unmute_moderation_list", { list });
}

export function blockModerationList(list: string): Promise<string> {
  return invoke<string>("block_moderation_list", { list });
}

export function unblockModerationList(blockUri: string): Promise<void> {
  return invoke("unblock_moderation_list", { blockUri });
}
