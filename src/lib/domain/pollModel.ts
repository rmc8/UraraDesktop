export interface PollAuthor {
  did: string;
  handle: string;
  displayName?: string | null;
}

export interface PollRecordView {
  uri: string;
  cid: string;
  author?: PollAuthor | null;
  options: string[];
  title?: string | null;
  createdAt: string;
  endsAt: string;
}

export interface PollOptionView {
  index: number;
  text: string;
  count: number;
}

export interface TokimekiPoll {
  poll: PollRecordView;
  options: PollOptionView[];
  totalVotes: number;
  isEnded: boolean;
  myVote?: number | null;
  myVoteUri?: string | null;
}
