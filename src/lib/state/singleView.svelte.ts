import type { FeedKind } from "$lib/domain/timelineFeed";

/** Active timeline tab in the single-column layout. */
export const singleView = $state<{ feed: FeedKind }>({ feed: "following" });
