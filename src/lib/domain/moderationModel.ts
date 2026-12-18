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
