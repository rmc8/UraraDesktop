import { invoke } from "@tauri-apps/api/core";
import type { TokimekiPoll } from "$lib/domain/pollModel";

export function getTokimekiPoll(pollUri: string): Promise<TokimekiPoll> {
  return invoke<TokimekiPoll>("get_tokimeki_poll", { pollUri });
}

export function voteTokimekiPoll(
  pollUri: string,
  pollCid: string,
  optionIndex: number,
): Promise<string> {
  return invoke<string>("vote_tokimeki_poll", {
    pollUri,
    pollCid,
    optionIndex,
  });
}

export function unvoteTokimekiPoll(voteUri: string): Promise<void> {
  return invoke("unvote_tokimeki_poll", { voteUri });
}
