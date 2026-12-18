import { invoke } from "@tauri-apps/api/core";
import type {
  ComposeImage,
  ComposePollPayload,
  CreatedPost,
  PostRef,
  ReplyRestriction,
} from "$lib/domain/composeModel";

export interface CreatePostInput {
  text: string;
  replyRoot: PostRef | null;
  replyParent: PostRef | null;
  quote: PostRef | null;
  images: ComposeImage[];
  poll?: ComposePollPayload | null;
  langs?: string[];
  replyRestriction?: ReplyRestriction;
  allowQuotes?: boolean;
  selfLabels?: string[];
}

export function createPost(input: CreatePostInput): Promise<CreatedPost> {
  const args: Record<string, unknown> = {
    text: input.text,
    replyRoot: input.replyRoot,
    replyParent: input.replyParent,
    quote: input.quote,
    images: input.images,
  };
  if (input.langs && input.langs.length > 0) {
    args.langs = input.langs;
  }
  if (input.replyRestriction) {
    args.replyRestriction = input.replyRestriction;
  }
  if (typeof input.allowQuotes === "boolean") {
    args.allowQuotes = input.allowQuotes;
  }
  if (input.selfLabels && input.selfLabels.length > 0) {
    args.selfLabels = input.selfLabels;
  }
  if (input.poll) {
    args.poll = { options: input.poll.options, endsAt: input.poll.endsAt };
  }
  return invoke<CreatedPost>("create_post", args);
}
