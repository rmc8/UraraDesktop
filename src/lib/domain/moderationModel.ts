export interface ModerationActor {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  description?: string | null;
}

export interface BlockedActor extends ModerationActor {
  blockUri: string;
}

export interface LabelerSummary {
  did: string;
  handle: string;
  displayName?: string | null;
  description?: string | null;
  avatar?: string | null;
}

export interface ModerationListSummary {
  uri: string;
  name: string;
  description?: string | null;
  listItemCount?: number | null;
  muted: boolean;
  blocked: boolean;
  blockUri?: string | null;
  creatorHandle?: string | null;
}
