# Feature gap inventory

Comparison of UraraDesktop against the reference clients in `../Urara` (Android) and
`../tokimekibluesky`. Features are grouped by user value. "Status" reflects what is
still missing in UraraDesktop unless noted.

## High priority

- [x] Pin a post to the profile — reference: Urara `ui/components/PostComponents.kt`,
  `ui/util/PostActions.kt`. Implemented in UraraDesktop (post menu pin/unpin plus
  profile badge).
- [x] Report post / account — reference: Urara `PostDialogs.kt`, tokimeki
  `lib/components/report/ReportModal.svelte`.
- [x] Starter packs (view, follow all, search, create) — detail view,
  follow-all, profile tab, URI opener, and starter pack search in Explore are
  implemented. Creating a pack from Explore creates a backing list, adds
  members, publishes the starter pack record, and rolls back the list on
  failure.
- [x] Mute a thread — thread view/column toggle and muted notice implemented.
- [x] Post likes / reposts / quotes lists — post menu opens a tabbed dialog
  with pagination.
- [x] Auto-translate / translate post — post menu translate with original/translation
toggle, auto-translate for posts whose declared language differs from the target,
and a translation language setting in local preferences.
- [x] Verification badges and known followers — verified badges are shown on profiles,
posts, quotes, and actor rows (with a preference to hide them); profiles show shared
followers with a paginated dialog.
- [x] Profile-scoped post search — the profile header opens an inline search over that
account's posts using the author search filter.
- [x] Moderation lists — moderation settings create, rename, delete, and manage members
of modlist-purpose lists, and mute or block the whole list.
- [x] Activity subscriptions — profiles allow subscribing to new posts/replies from an
account, and the preference is stored on the profile viewer state.
- [x] Extra notification types — likes/reposts via repost, starter pack joins,
subscribed posts, and verification notices are configurable.

## Medium priority

- [x] Advanced media viewer and player controls (gallery gestures, PiP, fullscreen,
  volume) — image viewer now supports wheel/keyboard zoom, double-click zoom,
  swipe navigation, and a zoom reset; video controls add mute, volume, PiP, and
  fullscreen buttons.
- [x] Advanced search filters (date range, language, from/mentions, sort, exact
  phrase) — filter panel in the full search view.
- [x] Extra profile tabs (feeds, lists, starter packs, videos) — videos tab fetches
  author feed with the `posts_with_video_only` filter.
- [x] Per-post reply gate and quote controls in the composer — reply restriction
  and quote gate selects; postgate record is created when quotes are disabled.
- [x] Emoji and GIF pickers — local emoji grid and Klipy GIF search (requires
  `PUBLIC_KLIPY_API_KEY`).
- [x] Profile links and image cropper — profile link display/editor and centered
  zoom cropping for avatar/banner. Live status is shown as a LIVE badge on the
  profile header when the account has an active status.
- [x] Content and media settings (require ALT text, autoplay, reduce motion, hide
  reaction counts) — stored in local preferences and applied by the composer,
  video embeds, post cards, and a global reduced-motion class.
- [x] Local keyword mute rules — device-local keyword list layered on top of server
  muted words, editable in the muted settings tab.
- [x] Privacy/account extras (repo export, email 2FA) — CAR repository download
  from the account tab and an email auth-factor toggle.
- [x] Dedicated feeds discovery/search screen — `ExploreView` with local filter,
  reachable from search and the command palette.
- [x] Interests settings — interest tags are editable in the content settings tab and
  saved as the account interests preference.
- [x] Thread reply folding — reply branches collapse, hide their children, and show the
  first three replies before expanding the rest.
- [x] Video feed and hashtag/topic pages — a videos feed column (`posts_with_video_only`
  for actor feeds, filtered Discover otherwise), tag clicks open a topic view with
  Top/Latest tabs, and Spotlight/Explore includes an Atmosphere app browser.
- [x] Named deck workspaces and finer column settings — multiple named decks per
  account, per-column custom name, media column count, language filter, refresh
  interval, and column/tile display modes.

## Low priority

- [x] Scheduled posts — device-local per-account schedule with a composer dialog,
  periodic due-publish runner, failure status, and retry/remove controls.
- [x] Self-labels — composer self-label selection (porn, sexual, nudity,
  graphic-media, violence, hate, spam).
- [x] Advanced per-post gate editing UI — own posts expose a gates dialog that reads
  and updates threadgate/postgate records (reply restriction, quote gate, preserving
  list-based reply restrictions).
- [ ] Whispers — intentionally not implemented; requires the external TOKIMEKI
  schedule/whisper API and service-auth flow.
- [x] Feed builder (local filter presets) — create named presets that combine
  the quick filters (media-only, hide reposts/replies, Japanese-only), apply
  them from the filter bar, and persist per account. Publishing custom feed
  generators to PDS remains open.
- [x] Deck extras (column catalog, icon picker, auto-scroll, tiling) — column
  catalog, icon picker, per-column auto-scroll interval, tile/grid display mode, and a
  media gallery column layout are implemented.
- [x] Zen mode and quick filter bar — zen mode hides the sidebar, right rail, and
  reaction counts (toggle from settings, palette, or shortcut); the quick filter
  bar supports media-only, hide reposts, hide replies, and Japanese-only filters.
  A post inspector dialog and a dedicated media gallery column layout are implemented.
- [x] Onboarding wizard — first-run tour covering layout, theme, and shortcuts;
  reopenable from the command palette.
- [x] Settings search, backup/export, custom keybindings — cross-tab settings
  search, JSON backup export/import, and a keybinding editor (single keys and
  two-key sequences) are implemented.
- [x] Labeler subscription — subscribed labelers are listed in the moderation
  settings with subscribe (handle/DID) and unsubscribe controls; per-label
  visibility rules remain handled by the content label settings.
- [x] ATProto repo/lexicon explorer and live event stream — AT-URI record
  lookup, repository collection listing, and a filtered Jetstream live commit
  stream (clickable events open the record inspector) in the ATProto explorer
  view.
- [x] Theme builder — custom light/dark accent colors with automatic
  contrast-aware foreground and soft container colors.
- [x] Live Bluesky service status — polls the public status summary and shows a
  dismissible incident banner with a link to details.
- [x] Realtime follows/listeners — Jetstream stream for followed accounts' new
  posts and reposts, a realtime refresh option on following columns, and a
  listener dialog (status, follow count, reconnect/disconnect) in the command
  palette.
- [ ] AI alt-text — reference: tokimeki `routes/api/ai/alt`.
- [x] Tip jar / support — dialog and settings/command palette entry points linking
  to GitHub Sponsors, Buy Me a Coffee, and OFUSE.

## Already present in UraraDesktop

Drafts, polls, chat (requests, reactions, groups, mute/leave, log-based realtime
refresh), bookmarks (official bookmark API, including a bookmarks feed), lists,
saved-feed pin/order, moderation mute/block, muted words, notification preferences and
extra types, content labels and adult prefs, chat settings, hidden posts, thread view
and feed prefs, profile editing (name/bio/avatar/banner/pronouns/links), verification
badges, known followers, activity subscriptions, moderation lists, profile post search,
interests settings, deck layout, named deck workspaces, command palette, keyboard
shortcuts, tray and desktop notifications, tray unread breakdown, Explore feeds,
recent/saved searches, single-layout feed views, official video upload with job-status
polling, image layout preferences, topic pages, Atmosphere app browsing, i18n across
7 locales.
