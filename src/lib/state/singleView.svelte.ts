import type { FeedKind } from "$lib/state/timeline.svelte";

/** Active timeline tab in the single-column layout. */
export const singleView = $state<{ feed: FeedKind }>({ feed: "following" });
