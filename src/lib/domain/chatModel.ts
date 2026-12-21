export interface ChatMember {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  role?: string | null;
}

export interface ConvoSummary {
  id: string;
  kind?: "direct" | "group";
  name?: string | null;
  memberCount?: number | null;
  members: ChatMember[];
  lastText?: string | null;
  lastSentAt?: string | null;
  lastSenderDid?: string | null;
  unreadCount: number;
  muted: boolean;
  joinLink?: ChatJoinLink | null;
  joinRequestCount?: number | null;
  lockStatus?: string | null;
}

export interface ChatJoinLink {
  code: string;
  enabledStatus: string;
  joinRule: string;
  requireApproval: boolean;
}

export interface ChatJoinRequest {
  convoId: string;
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  requestedAt: string;
}

export interface ChatJoinRequestPage {
  requests: ChatJoinRequest[];
  cursor?: string | null;
}

export interface GroupJoinResult {
  status: string;
  convo?: ConvoSummary | null;
}

export interface ChatReaction {
  value: string;
  senderDid: string;
  createdAt: string;
}

export interface ChatMessage {
  id: string;
  senderDid: string;
  senderName?: string | null;
  text: string;
  sentAt: string;
  reactions?: ChatReaction[];
  replyTo?: ChatReplyPreview | null;
}

export interface ChatReplyPreview {
  id?: string | null;
  senderDid?: string | null;
  text?: string | null;
  unavailable?: "deleted" | "beforeJoin" | null;
}

export interface ConvoPage {
  convos: ConvoSummary[];
  cursor?: string | null;
}

export interface MessagePage {
  messages: ChatMessage[];
  cursor?: string | null;
}

export interface ChatUnreadCounts {
  unreadAcceptedConvos: number;
  unreadRequestConvos: number;
}

export interface ChatMemberPage {
  members: ChatMember[];
  cursor?: string | null;
}

export type ChatStatus = "idle" | "loading" | "ready" | "error";

/** Quick reactions offered in the chat message picker. */
export const QUICK_REACTIONS = ["👍", "❤️", "😂", "🎉", "👀", "🙏"] as const;

export interface ReactionGroup {
  value: string;
  count: number;
  mine: boolean;
}

/** Group reactions by emoji value while keeping first-seen order. */
export function groupReactions(
  reactions: readonly ChatReaction[] | undefined,
  myDid: string | undefined,
): ReactionGroup[] {
  const groups = new Map<string, ReactionGroup>();
  for (const reaction of reactions ?? []) {
    const existing = groups.get(reaction.value);
    if (existing) {
      existing.count += 1;
      if (myDid && reaction.senderDid === myDid) existing.mine = true;
    } else {
      groups.set(reaction.value, {
        value: reaction.value,
        count: 1,
        mine: Boolean(myDid && reaction.senderDid === myDid),
      });
    }
  }
  return [...groups.values()];
}

export function isGroupConvo(convo: ConvoSummary): boolean {
  return convo.kind === "group" || convo.members.length > 2;
}
