import { invoke } from "@tauri-apps/api/core";
import type { WirePost as WireTimelinePost } from "$lib/domain/feedWire";

export function likePost(uri: string, cid: string): Promise<string> {
  return invoke<string>("like_post", { uri, cid });
}

export function unlikePost(uri: string): Promise<void> {
  return invoke("unlike_post", { uri });
}

export function repostPost(uri: string, cid: string): Promise<string> {
  return invoke<string>("repost_post", { uri, cid });
}

export function unrepostPost(uri: string): Promise<void> {
  return invoke("unrepost_post", { uri });
}

export function bookmarkPost(uri: string, cid: string): Promise<void> {
  return invoke("bookmark_post", { uri, cid });
}

export function unbookmarkPost(uri: string): Promise<void> {
  return invoke("unbookmark_post", { uri });
}

export function deletePost(uri: string): Promise<void> {
  return invoke("delete_post", { uri });
}

export interface EditedPost {
  uri: string;
  cid: string;
}

export function editPost(
  uri: string,
  text: string,
  langs: string[],
  alts?: string[],
  selfLabels?: string[],
): Promise<EditedPost> {
  return invoke<EditedPost>("edit_post", {
    uri,
    text,
    langs,
    alts: alts ?? null,
    selfLabels: selfLabels ?? null,
  });
}

export interface PostEditTarget {
  cid: string;
  text: string;
  langs: string[];
  imageAlts: string[];
  labels: string[];
  canLabel: boolean;
}

export function getPostEditTarget(uri: string): Promise<PostEditTarget> {
  return invoke<PostEditTarget>("get_post_edit_target", { uri });
}

export function getPostVersions(uri: string): Promise<WireTimelinePost[]> {
  return invoke<WireTimelinePost[]>("get_post_versions", { uri });
}

export interface PostGates {
  replyRestriction: string;
  allowQuotes: boolean;
}

export function getPostGates(uri: string): Promise<PostGates> {
  return invoke<PostGates>("get_post_gates", { uri });
}

export function updatePostGates(
  uri: string,
  replyRestriction: string,
  allowQuotes: boolean,
): Promise<PostGates> {
  return invoke<PostGates>("update_post_gates", {
    uri,
    replyRestriction,
    allowQuotes,
  });
}
