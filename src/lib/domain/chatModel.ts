export interface ChatMember {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
}

export interface ConvoSummary {
  id: string;
  members: ChatMember[];
  lastText?: string | null;
  lastSentAt?: string | null;
  lastSenderDid?: string | null;
  unreadCount: number;
  muted: boolean;
}

export interface ChatMessage {
  id: string;
  senderDid: string;
  text: string;
  sentAt: string;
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

export type ChatStatus = "idle" | "loading" | "ready" | "error";
