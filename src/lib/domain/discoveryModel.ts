import type { ActorResult } from "$lib/domain/actorModel";

export interface ActorFeedSummary {
  uri: string;
  title: string;
  description?: string | null;
  avatar?: string | null;
  creatorHandle?: string | null;
  likeCount?: number | null;
}

export interface ActorListSummary {
  uri: string;
  name: string;
  description?: string | null;
  avatar?: string | null;
  purpose: string;
  listItemCount?: number | null;
}

export interface StarterPackSummary {
  uri: string;
  cid: string;
  name: string;
  description?: string | null;
  creatorHandle: string;
  creatorDid: string;
  creatorName?: string | null;
  creatorAvatar?: string | null;
  listUri?: string | null;
  listItemCount?: number | null;
  joinedAllTimeCount?: number | null;
}

export interface StarterPackDetail {
  uri: string;
  cid: string;
  name: string;
  description?: string | null;
  creatorHandle: string;
  creatorDid: string;
  creatorName?: string | null;
  creatorAvatar?: string | null;
  listUri?: string | null;
  listItemCount?: number | null;
  joinedAllTimeCount?: number | null;
  members: ActorResult[];
  membersCursor?: string | null;
  feeds: ActorFeedSummary[];
}

export interface CreatedStarterPack {
  uri: string;
  listUri: string;
  added: number;
  failed: string[];
}

export interface FollowStarterPackResult {
  followed: number;
  alreadyFollowing: number;
  failed: number;
  total: number;
}
