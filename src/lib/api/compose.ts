import { invoke } from "@tauri-apps/api/core";
import type {
  ComposeImage,
  ComposePollPayload,
  CreatedPost,
  PostRef,
} from "$lib/domain/composeModel";

export interface CreatePostInput {
  text: string;
  replyRoot: PostRef | null;
  replyParent: PostRef | null;
  quote: PostRef | null;
  images: ComposeImage[];
  poll?: ComposePollPayload | null;
}

export function createPost(input: CreatePostInput): Promise<CreatedPost> {
  const args: Record<string, unknown> = {
    text: input.text,
    replyRoot: input.replyRoot,
    replyParent: input.replyParent,
    quote: input.quote,
    images: input.images,
  };
  if (input.poll) {
    args.poll = { options: input.poll.options, endsAt: input.poll.endsAt };
  }
  return invoke<CreatedPost>("create_post", args);
}
