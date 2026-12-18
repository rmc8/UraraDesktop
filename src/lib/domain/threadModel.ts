import type { AppError } from "$lib/domain/errors";
import type { WirePost } from "$lib/domain/feedWire";
import type { TimelinePost } from "$lib/domain/post";

export interface WireThreadReply {
  post: WirePost;
  replies: WireThreadReply[];
}

export interface WireThreadView {
  focus: WirePost;
  parents: WirePost[];
  replies: WireThreadReply[];
}

export interface ThreadReply {
  post: TimelinePost;
  replies: ThreadReply[];
}

export type ThreadStatus = "idle" | "loading" | "ready" | "error";

export interface ThreadState {
  uri: string | null;
  status: ThreadStatus;
  focus: TimelinePost | null;
  parents: TimelinePost[];
  replies: ThreadReply[];
  error: AppError | null;
}
