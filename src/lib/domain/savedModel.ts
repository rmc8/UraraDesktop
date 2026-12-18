export interface SavedFeedSummary {
  uri: string;
  title: string;
  avatar?: string | null;
  description?: string | null;
  creatorHandle?: string | null;
}

export interface SavedListSummary {
  uri: string;
  name: string;
  avatar?: string | null;
  description?: string | null;
  creatorHandle?: string | null;
}
