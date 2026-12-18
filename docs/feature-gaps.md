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
- [x] Starter packs (view, follow all, add members) — detail view, follow-all,
  profile tab, and URI opener implemented. Creating new packs and searching packs
  in-app are still open.
- [x] Mute a thread — thread view/column toggle and muted notice implemented.
- [x] Post likes / reposts / quotes lists — post menu opens a tabbed dialog
  with pagination.
- [ ] Auto-translate / translate post — reference: tokimeki `lib/translate.ts`,
  `lib/localTranslate.ts`, settings `AutoTranslateField.svelte`.

## Medium priority

- [ ] Advanced media viewer and player controls (gallery gestures, PiP, fullscreen,
  volume) — reference: tokimeki `lib/components/media/MediaLightbox.svelte`,
  `lib/components/video/*`. Target has a basic viewer and video embed.
- [x] Advanced search filters (date range, language, from/mentions, sort) —
  filter panel in the full search view. Exact-phrase/syntax helpers are still not
  surfaced as dedicated controls.
- [x] Extra profile tabs (feeds, lists, starter packs) — videos tab remains open.
- [x] Per-post reply gate and quote controls in the composer — reply restriction
  and quote gate selects; postgate record is created when quotes are disabled.
- [x] Emoji and GIF pickers — local emoji grid and Klipy GIF search (requires
  `PUBLIC_KLIPY_API_KEY`).
- [x] Profile links and image cropper — profile link display/editor and centered
  zoom cropping for avatar/banner. Live status remains open.
- [ ] Content and media settings (require ALT text, autoplay, reduce motion, hide
  reaction counts) — reference: Urara `settings/ContentAndMediaSettingsScreen.kt`.
- [ ] Local keyword mute rules — reference: Urara `data/local/LocalMuteStore.kt`,
  tokimeki `classes/keywordMuteState.svelte.ts`. Target uses server muted words only.
- [ ] Privacy/account extras (repo export, email 2FA) — reference: Urara
  `settings/PrivacyAndAccountScreen.kt`. Target has app passwords only.
- [x] Dedicated feeds discovery/search screen — `ExploreView` with local filter,
  reachable from search and the command palette.

## Low priority

- [ ] Scheduled posts — reference: tokimeki `publish/ScheduleModal.svelte`,
  `lib/scheduleApi.ts`.
- [ ] Self-labels, whispers, and per-post gates — reference: tokimeki
  `publish/SelfLabelLabel.svelte`, `WhisperModal.svelte`.
- [ ] Feed builder (custom feed creation) — reference: tokimeki
  `lib/components/feedbuilder/FeedBuilder.svelte`.
- [ ] Deck extras (column catalog, icon picker, auto-scroll, tiling) — reference:
  tokimeki `column/catalog/*`, `ColumnIconPicker.svelte`,
  `ColumnAutoScrolling.svelte`, `classes/tilingDragState.svelte.ts`.
- [ ] Zen mode, quick filter bar, post inspector, media gallery mode — reference:
  Urara `settings/AdvancedSettingsScreen.kt`.
- [ ] Onboarding wizard — reference: tokimeki `lib/onboarding/OnboardingWizard.svelte`.
- [ ] Settings search, backup/export, custom keybindings — reference: tokimeki
  `settings/SettingsSearch.svelte`, `SettingsBackup.svelte`,
  `KeyboardBindingsField.svelte`.
- [ ] Labeler subscription and label management — reference: tokimeki
  `lib/components/labeler/*`, Urara `ModerationScreen.kt`.
- [ ] ATProto repo/lexicon explorer and live event stream — reference: tokimeki
  `lib/components/explorer/*`.
- [ ] Realtime follows/listeners, support prompts, AI alt-text, theme builder —
  reference: tokimeki `realtime/*`, `support/*`, `routes/api/ai/alt`,
  `lib/theme/builder/*`.
- [ ] Tip jar / support — reference: Urara `data/billing/TipJarBillingManager.kt`.

## Already present in UraraDesktop

Drafts, polls, chat (requests, reactions, groups, mute/leave), bookmarks, lists,
saved-feed pin/order, moderation mute/block, muted words, notification preferences,
content labels and adult prefs, chat settings, hidden posts, thread view and feed
prefs, profile editing (name/bio/avatar/banner), deck layout, command palette,
keyboard shortcuts, tray and desktop notifications, tray unread breakdown, Explore
feeds, recent/saved searches, single-layout feed views, i18n across 7 locales.
