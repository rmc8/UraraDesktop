export interface ActorResult {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  description?: string | null;
  verified?: boolean;
}

export interface WireActorPage {
  actors: ActorResult[];
  cursor?: string | null;
}
