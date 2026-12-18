import type { WireAuthor } from "$lib/domain/feedWire";
import type { PostAuthor } from "$lib/domain/post";

export interface WireNotification {
  id: string;
  reason: string;
  author: WireAuthor;
  text: string;
  indexedAt: string;
  isRead: boolean;
  reasonSubject?: string | null;
}

export interface WireNotificationPage {
  notifications: WireNotification[];
  cursor?: string | null;
}

export interface NotificationItem {
  id: string;
  reason: string;
  author: PostAuthor;
  text: string;
  indexedAt: string;
  isRead: boolean;
  reasonSubject: string | null;
}
