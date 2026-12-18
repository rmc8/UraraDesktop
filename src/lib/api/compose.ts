import { invoke } from "@tauri-apps/api/core";
import type { ComposeImage, PostRef } from "$lib/domain/composeModel";

export interface CreatePostInput {
  text: string;
  replyRoot: PostRef | null;
  replyParent: PostRef | null;
  quote: PostRef | null;
  images: ComposeImage[];
}

export function createPost(input: CreatePostInput): Promise<PostRef> {
  return invoke<PostRef>("create_post", {
    text: input.text,
    replyRoot: input.replyRoot,
    replyParent: input.replyParent,
    quote: input.quote,
    images: input.images,
  });
}
