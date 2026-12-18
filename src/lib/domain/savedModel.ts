export interface SavedFeedSummary {
  id: string;
  uri: string;
  title: string;
  pinned: boolean;
  avatar?: string | null;
  description?: string | null;
  creatorHandle?: string | null;
}

export interface SavedFeedPreferenceInput {
  id: string;
  value: string;
  pinned: boolean;
}

export interface SavedListSummary {
  uri: string;
  name: string;
  avatar?: string | null;
  description?: string | null;
  creatorHandle?: string | null;
}

export interface ListMemberSummary {
  uri: string;
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
}

export interface ListMemberPage {
  members: ListMemberSummary[];
  cursor?: string | null;
}
