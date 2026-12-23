# Urara Desktop

A desktop client for Bluesky / AT Protocol built with Tauri 2, SvelteKit, and an ATrium-based Rust backend.

Repository: <https://github.com/rmc8/UraraDesktop>

## Status

Early development (`0.1.0`). The app shell, design tokens, the ATrium-backed OAuth + DPoP sign-in flow, keychain session persistence, multi-account switching and adding, the live Following and Discover feeds with cursor pagination, infinite scroll, live Jetstream updates for Following, periodic latest-post refresh, a configurable deck layout (Following, Discover, Bookmarks, saved custom feeds and lists, notifications, messages, search, profiles, threads) with per-column reply/repost filters, saved search columns, and J/K post navigation, Notifications with unread badge and mark-seen, Profiles with editing (display name, bio, avatar, banner), Search, Thread detail views, direct messages (conversation list, message history, sending, read receipts, message requests, message reactions, group chats with member management), real like / repost / bookmark actions, a repost menu with quote posting, mute / block moderation, notification filters (mentions, likes, reposts, follows), saved feed pin/reorder and list management, and the composer (text with RichText facets, up to 4 images with ALT text, quote and reply previews, thread posting, polls, multiple per-account drafts with a drafts dialog, optimistic timeline insertion, and post deletion) are implemented.

## Stack

- **Desktop shell**: Tauri 2
- **Frontend**: Svelte 5 / SvelteKit 2 (adapter-static SPA), TypeScript, Tailwind CSS v4, shadcn-svelte (`nova` preset)
- **Backend**: Rust + ATrium (`atrium-oauth`, `atrium-api`, `atrium-identity`)

## Prerequisites

- Node.js 24+ and pnpm 12+
- Rust stable (1.85+ recommended; this project is developed on 1.100)
- Tauri prerequisites for your OS: see <https://v2.tauri.app/start/prerequisites/>
  - macOS: Xcode Command Line Tools
  - Windows: WebView2 + MSVC build tools
  - Linux: `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libxdo-dev`, `libssl-dev`, `patchelf`, `build-essential`, `file`

## Commands

| Task | Command |
|---|---|
| Install dependencies | `pnpm install` |
| Run desktop app in development | `pnpm tauri dev` |
| Check frontend types | `pnpm check` |
| Run frontend tests | `pnpm test` |
| Build frontend | `pnpm build` |
| Check version sync | `pnpm version:check` |
| Build desktop bundle | `pnpm tauri build` |
| Build desktop bundle (debug) | `pnpm tauri build --debug` |
| Sign local macOS debug bundle | `scripts/macos-dev-signing.sh sign` |
| Rust format check | `cargo fmt --manifest-path src-tauri/Cargo.toml --check` |
| Rust lint | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` |

## macOS local code signing

Ad-hoc signed debug bundles change their signature on every rebuild, so macOS asks for Keychain permission again after each build. Use the local self-signed developer certificate instead:

```bash
scripts/macos-dev-signing.sh setup   # creates state under ~/Library/Application Support/UraraDesktop/dev-signing
scripts/macos-dev-signing.sh trust   # once, from a terminal; approve the password/Touch ID prompt
# if trust fails with "no user interaction was possible", run:
scripts/macos-dev-signing.sh trust-admin   # once, asks for your login password (sudo)
# over SSH, use this instead (temporarily relaxes trust-settings authorization, then restores it):
scripts/macos-dev-signing.sh trust-ssh
pnpm tauri build --debug --bundles app
scripts/macos-dev-signing.sh sign    # signs the debug .app bundle
```

Pass an explicit app path to sign another copy, for example `scripts/macos-dev-signing.sh sign "/Applications/Urara Desktop.app"`. On the first launch of a signed build, choose "Always Allow" for Keychain access once; subsequent builds signed with the same certificate reuse that trust. The certificate and keychain live outside the repository; never commit them.

## Test credentials

Copy `.example.env` to `.env` and fill in throwaway Bluesky test accounts (optionally set `PUBLIC_KLIPY_API_KEY` to enable GIF search in the composer). `.env` is gitignored; never commit real credentials. To test multiple accounts in the app, open the account dialog from the sidebar and choose "Use app password" with the values from `.env` (app-password sessions are memory-only). Saved accounts stay listed in the dialog: "Sign out" keeps them for switching, "Switch" makes one active, and the × button removes it. The same values work for scripts that call XRPC directly. Use the third test account only for non-visible verification such as DM/backend checks; never surface it in UI, logs, screenshots, or commits.

## Authentication (ATrium)

The Rust backend owns the OAuth 2.1 flow via `atrium-oauth`:

- `atrium-identity` resolves handles/DIDs (PLC + DNS/well-known, including DoH TXT via `doh-handle-resolver`).
- A loopback listener is bound on `127.0.0.1:<random port>/callback` exactly once per app run.
- The client uses the AT Protocol localhost development metadata with a stable `client_id` (`http://localhost?redirect_uri=http://127.0.0.1/callback&scope=...`) and scopes `atproto transition:generic transition:chat.bsky`. The `client_id` intentionally omits the ephemeral listener port: refresh tokens are bound to the `client_id` that requested them, and RFC 8252 lets the authorization server accept any loopback port when the registered redirect URI has none, so sessions stay refreshable across restarts.
- `OAuthClient::authorize` is called with the Bluesky entryway `https://bsky.social` and performs PAR + PKCE + DPoP; the entryway's sign-in page collects the account handle, so the UI needs no handle/DID input. `OAuthClient::callback` exchanges the code and stores the session via `KeychainSessionStore`. `OAuthSession` refreshes access tokens automatically on API calls. Custom PDS accounts would need an explicit handle/PDS input later.
- An optional app-password login is available from the same account dialog for manual QA (`password_login`): `ViewerAgent` in `src-tauri/src/atproto/viewer.rs` wraps both the OAuth agent and an Atrium `CredentialSession` (`atrium-xrpc-client`). Password sessions stay in memory and are not written to the keychain. AT Protocol does not allow OAuth sessions to list/create/revoke app passwords or change email settings; the Account settings tab shows a note pointing to bsky.app for OAuth sessions.
- `refresh_session` validates the active account (forcing a `refreshSession` for app-password sessions) and refreshes its profile; `ATrium` otherwise refreshes expired tokens automatically on API calls, persisting rotated OAuth sessions through the keychain store. The dialog has a session-refresh button and `+page.svelte` silently refreshes every 15 minutes while visible.
- `get_timeline` takes a `TimelineFeed` object (`{"kind":"following"}`, `discover`, `bookmarks`, or `feed` with a validated `at://` `uri`) and an optional cursor: Following uses `app.bsky.feed.getTimeline`, Discover uses `app.bsky.feed.getFeed` with Bluesky's curated Discover feed, Bookmarks uses `app.bsky.bookmark.getBookmarks`, and custom feeds use `app.bsky.feed.getFeed`. `list_saved_feeds` reads `SavedFeedsPrefV2`/legacy saved feeds (excluding Discover) and resolves titles via `getFeedGenerators`.
- `start_following_stream` opens a Jetstream v2 WebSocket (`wss://jetstream.us-east.bsky.network/xrpc/network.bsky.jetstream.subscribeEvents`) filtered to followed DIDs, hydrates new `app.bsky.feed.post` commits with `getPosts`, and emits `timeline-new-posts`; `stop_following_stream` (and logout) cancels it. Discover still refreshes via the 20s polling fallback.
- Multiple accounts are supported: the account dialog opens from the sidebar account row in every layout and lists saved accounts (`list_accounts`). `switch_account` makes another saved account active (restoring its OAuth agent on demand), `oauth_logout` signs out the active account while keeping it saved, and `remove_account` revokes and deletes it. Switching stops the stream and the frontend reloads every feed and deck column. The connected dialog's "Add account" toggle lets you sign in another account (OAuth or app password) without signing out first; failures restore the active account.
- Deck columns are stored in localStorage (`urara-desktop.deck`): add columns from the built-in feeds or saved custom feeds, refresh/move/remove them from the column menu. Feed column menus also toggle hiding replies/reposts inline. Search columns save their last query as the column title and re-run it on mount. `J`/`K` move a highlight to the next/previous post in the active column or view. The manage dialog also pins/reorders saved feeds via `update_saved_feeds` (writing `SavedFeedsPrefV2` through `putPreferences` while preserving other preferences) and creates, edits, deletes curation lists and manages their members. The sidebar compose button opens the shared composer dialog.
- Read-only display views: Notifications (`get_notifications` via `app.bsky.notification.listNotifications`, plus `get_unread_count` and `update_notifications_seen`; the badge polls with the 20s refresh), Profiles (`get_profile` + `get_author_feed`), Search (`search_posts` + `search_actors`), and Thread detail (`get_post_thread`, focus with parent chain and nested replies) are shown from the sidebar and by clicking post authors, timestamps, or reply counts. Notification rows open the subject thread for likes/reposts, their own thread for replies/mentions/quotes, and the profile for follows. `src-tauri/src/atproto/social.rs` maps these DTOs; only `http`/`https` avatar and banner URLs are forwarded.
- Direct messages: `src-tauri/src/atproto/chat.rs` implements `list_convos`, `get_messages`, `send_message`, `mark_convo_read`, `start_convo` (`getConvoForMembers`), `get_chat_unread_counts`, message reactions (`add_message_reaction` / `remove_message_reaction`), message requests (`list_convo_requests` / `accept_convo`), and group chats (`create_group_chat`, `get_convo_members`, `add_group_members`, `remove_group_member`, `edit_group_name`, `leave_convo`). Chat XRPC calls go through Atrium's `api_with_proxy(did:web:api.bsky.chat, AtprotoServiceType::BskyChat)`; without the proxy header the PDS rejects the token audience. `MessagesView.svelte`/`MessagesColumn.svelte` provide a conversation list with Chats/Requests tabs, unread badges and group avatars, a message pane with sending and older-message loading, reaction picker/badges, request acceptance, and group create/settings dialogs; the profile Message button creates or opens a direct conversation. The API returns message pages newest-first and `src/lib/state/chat.svelte.ts` reverses each page into chronological order. Read receipts call `updateRead` and refresh chat unread counts.
- Engagement actions: `like_post` / `unlike_post` and `repost_post` / `unrepost_post` create and delete `app.bsky.feed.like` / `app.bsky.feed.repost` records through `createRecord` / `deleteRecord` (validating the active account's DID and record collection); `bookmark_post` / `unbookmark_post` call the bookmark endpoints. `src/lib/state/postActions.svelte.ts` keeps optimistic overlays shared by every card, rolling back and showing `action.error` on failure, and clears on account changes. Post DTOs include `cid` and viewer `likeUri` / `repostUri`. The repost action opens a menu to repost/unrepost or quote the post; the composer's quote mode submits a quote post. Without the Tauri backend (browser preview and tests), toggles update local state only.
- Composer and posting: `create_post` supports RichText facets (links, mentions, hashtags), up to 4 base64 images with ALT text (validated size/MIME, uploaded via `upload_blob`), replies, quotes, and `recordWithMedia` embeds. Optional polls write a `tech.tokimeki.poll.poll` record and attach an external poll embed (polls cannot be combined with images; quoting uses `recordWithMedia`), rolling back the post if poll creation fails. It returns `{ uri, cid, pollUrl }` so the composer can chain thread posts; `delete_post` removes only the active account's `app.bsky.feed.post` records. `src/lib/state/compose.svelte.ts` inserts the published post optimistically into compatible timelines and replaces it with the server copy when the background refresh or stream returns it. New-post drafts are stored per account in localStorage (`urara-desktop.drafts.<did>`) via `state/drafts.svelte.ts` as a JSON list including images, thread state, and polls, with the legacy `urara-desktop.draft.<did>` key migrated on load. The composer toolbar opens `DraftsDialog` to switch between, delete, or start multiple drafts; it also warns about images without ALT text and shows a preview card for the reply target or quoted post.
- Profile editing and moderation: `update_profile` reads the existing `app.bsky.actor.profile` record, preserves unrelated fields, uploads avatar/banner blobs, and `putRecord`s `self`. `mute_actor` / `unmute_actor` call the graph mute procedures; `block_actor` avoids duplicates using profile viewer state and creates `app.bsky.graph.block` records, `unblock_actor` deletes them, and `list_mutes` / `list_blocks` power the sidebar moderation dialog (`ModerationSettingsDialog.svelte`). Profile header DTOs include `muted`, `blockedBy`, and `blocking`. Blocking from a post menu also strips the actor's posts from loaded timelines, threads, and profiles.
- Tauri commands exposed to the frontend: `oauth_start` (no arguments), `password_login`, `oauth_complete`, `refresh_session`, `oauth_current_account`, `list_accounts`, `switch_account`, `remove_account`, `oauth_logout`, `get_timeline`, `list_saved_feeds`, `update_saved_feeds`, `list_saved_lists`, `create_list`, `update_list`, `delete_list`, `get_list_members`, `add_list_member`, `remove_list_member`, `get_notifications`, `get_unread_count`, `update_notifications_seen`, `get_profile`, `get_author_feed`, `search_posts`, `search_actors`, `get_follows`, `get_followers`, `get_post_thread`, `like_post`, `unlike_post`, `repost_post`, `unrepost_post`, `bookmark_post`, `unbookmark_post`, `toggle_standard_site_reaction`, `update_profile`, `mute_actor`, `unmute_actor`, `block_actor`, `unblock_actor`, `list_mutes`, `list_blocks`, `create_post`, `delete_post`, `follow_actor`, `unfollow_actor`, `list_convos`, `list_convo_requests`, `accept_convo`, `get_messages`, `send_message`, `mark_convo_read`, `start_convo`, `get_chat_unread_counts`, `add_message_reaction`, `remove_message_reaction`, `create_group_chat`, `get_convo_members`, `add_group_members`, `remove_group_member`, `edit_group_name`, `leave_convo`, `start_following_stream`, `stop_following_stream`.

> **Storage note:** OAuth sessions and DPoP keys for every saved account are stored in one encrypted keychain entry (macOS Keychain / Windows Credential Manager / Linux Secret Service) under service `com.rmc8.desktop.urara`, together with profile summaries and the last active DID. `src-tauri/src/auth/session_store.rs` wraps `keyring`; the previous single-account entry is migrated on read. `remove_account` clears the account locally even if server-side revocation fails. App-password sessions are never written to the keychain. When the keychain refuses access (locked keychain or an unbundled dev binary), accounts stay in memory for the current run and a warning is logged instead of failing login.

## Project layout

```
src/                          SvelteKit frontend
  app.css                     Tailwind v4 + shadcn-svelte + Urara design tokens (`--u-*`)
  lib/api/                    Typed wrappers around Tauri commands and events (timeline, profile)
  lib/state/                  Runes state modules (`*.svelte.ts`) and their tests
                              (auth, chat, compose, deck, deckDrag, deckUi, followList, i18n,
                              layout, menuEvents, moderation, navigation, notifications,
                              drafts, postActions, postFocus, profile, savedFeeds, savedLists, search,
                              shortcuts, sidebar, singleView, standardSiteActions, theme, thread,
                              timeline, timelineLifecycle, timelineStream, viewport)
                              plus columnRegistry.ts for deck column state hooks
  lib/domain/                 Pure models, helpers, state transitions, and utilities with tests
                              (timelineFeed, deckModel, profileModel, post, feedWire, richText,
                              embedProviders, externalPlayer, notificationFormat,
                              notificationGroups, deckPresentation, scrollMemory, clipboard,
                              errors, time, utils, responsive, dialogSize)
  lib/components/app/         Sidebar, RightRail, LayoutToggle, ShortcutsDialog, LoginPanel,
                              SettingsDialog, ThemeSettingsPanel, ModerationSettingsPanel,
                              CommandPalette
  lib/components/compose/     Composer, ComposerDialog, DraftsDialog
  lib/components/deck/        DeckView, DeckColumn variants, add/manage/settings dialogs
  lib/components/embeds/      PostEmbed, EmbedMedia/Video/Poll/Loop, QuoteEmbed
  lib/components/feed/        SingleFeedView for arbitrary feeds in the single-column layout
  lib/components/notifications/ Notification views, column, row, filter bar
  lib/components/profile/     ProfileView/Column, ProfileTabs, ProfileEditDialog, FollowListDialog
  lib/components/messages/    MessagesView, MessagesColumn, ChatMessageItem, NewGroupDialog,
                              GroupSettingsDialog
  lib/components/search/      SearchView, SearchColumn, SearchIdlePanel
  lib/components/thread/      ThreadDetailView, ThreadColumn
  lib/components/post/        PostCard, PostAvatar, RichText, TimelineLoadMore, TimelineState
  lib/components/brand/       UraraLogo, StandardSiteLogo
  lib/components/ui/          shadcn-svelte primitives (button, input, badge, avatar, dialog, dropdown-menu, separator, tabs, tooltip, scroll-area)
  lib/i18n/                   Translation catalogs (en, ja, de, es, fr, ko, pt)
src-tauri/                    Tauri + Rust backend
  src/lib.rs                  Tauri commands and app setup
  src/error.rs                Typed command errors
  src/desktop.rs              Native menu, tray, and window state
  src/auth/                   ATrium OAuth service, password login, loopback callback server,
                              dev login, and OS keychain session store
  src/atproto/                ViewerAgent, timelines, social reads, chat, actions, moderation,
                              polls, Standard.site, and the Jetstream stream
  capabilities/               Tauri permissions (default window + opener/event)
  tauri.conf.json             Window/bundle metadata (`com.rmc8.desktop.urara`)
```

## Roadmap

- [x] Externalize all UI strings into 7-language message catalogs (en/ja/de/es/fr/ko/pt) and stop adding hardcoded text
- [x] Return structured error codes from Rust commands and localize them in the frontend
- [x] Localize the loopback OAuth callback page (e.g. via `Accept-Language`)
- [x] Persist OAuth sessions/DPoP keys in the OS keychain; restore accounts on launch
- [x] Rust read layer for the home timeline (ATrium / `atrium-api`) with pagination
- [x] Live Following feed updates over Jetstream with reconnect/backoff
- [x] Configurable deck columns persisted locally (Following, Discover, Bookmarks, saved custom feeds)
- [x] Notifications, profiles, post/actor search, and thread detail read views
- [x] Notification unread count, mark-seen, and subject navigation
- [x] Direct messages: conversation list, message history, sending, read receipts
- [x] Like, repost, and bookmark actions
- [x] Rust commands for posting, deletion, and image upload
- [x] Composer with RichText facets, image/ALT upload, quote/reply previews, threads, drafts, and optimistic timeline insertion
- [x] Profile editing (display name, bio, avatar, banner)
- [x] Mute and block moderation with account lists
- [x] Chat reactions and group management
- [x] Composer polls
- [x] Deck filters, saved search columns, and J/K post navigation
- [x] Message requests with accept flow
- [x] Multiple drafts per account with a drafts dialog
- [x] Saved feed pin/reorder and list management with members
- [x] Notification filters for mentions, likes, reposts, and follows
- [x] Apply muted words, content labels, and hidden posts to feeds
- [x] Post interaction settings (reply restrictions, post language, and defaults)
- [x] Explore feeds, recent/saved searches, and single-layout feed views
- [x] Chat mute/leave actions, chat notification preferences, request notification routing, and tray unread breakdown
- [x] Unified settings dialog with appearance and moderation tabs plus the Cmd+, shortcut
- [x] Pin and unpin own posts on the profile
- [x] Command palette (Cmd+Shift+P) for navigation, settings, appearance, accounts, and recent searches
- [x] Route desktop notifications to the subject post and open chat requests, notifications, or messages from the tray
- [x] Instant startup from cached feed pages and offscreen rendering for timeline posts
- [x] Thread muting, content reports, and likes/reposts/quotes lists
- [x] Starter pack detail view, follow-all, and profile starter-pack tab
- [x] Advanced search filters, dedicated Explore view, and profile feeds/lists tabs
- [x] Emoji and GIF pickers, per-post quote gates, profile links, and image cropping
- [x] Draft GitHub Releases workflow for `v*` tags
- [x] Post translation, self-labels, local keyword mutes, and content/media preferences
- [x] Email 2FA toggle and CAR repository export in account settings
- [x] Profile videos tab and exact-phrase search filter
- [x] Media viewer zoom/swipe gestures, video PiP/volume/fullscreen controls
- [x] Local scheduled posts and settings backup with custom keyboard shortcuts
- [x] Cross-tab settings search, zen mode, timeline quick filters, and labeler subscriptions
- [x] Post inspector, onboarding tour, starter pack search, and support links
- [x] Custom accent colors, deck icon/auto-scroll settings, and Bluesky incident banner
- [x] ATProto explorer with record/collection lookup and filtered Jetstream live events
- [x] Starter pack creation dialog and saved local feed filter presets
- [x] Repost menu with quote posting
- [x] Replace remaining demo data in the UI with live backend data
- [x] Release workflows (macOS notarization, Windows signing, Linux packages)
- [x] Tablet-responsive layouts (Tauri mobile targets later)

Feature gap inventory against the reference clients: `docs/feature-gaps.md`.

## Releases

Pushing a tag like `v1.2.3` triggers `.github/workflows/release.yml`, which builds
macOS (Apple Silicon and Intel), Linux, and Windows bundles with `tauri-action`
and publishes them to a draft GitHub Release:

- macOS: `.dmg` (Apple Silicon and Intel)
- Windows: NSIS `.exe` and `.msi`
- Linux: `.deb`, `.rpm`, and `.AppImage`

The workflow fails early if the tag does not match the version in `package.json`,
`src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`. Run `pnpm version:check`
locally before tagging. Keep all three versions in sync.

Signing is optional and driven by repository secrets:

- macOS signing and notarization: `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`,
  `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`,
  `KEYCHAIN_PASSWORD`
- Windows Authenticode signing: `WINDOWS_CERTIFICATE` (base64 PFX),
  `WINDOWS_CERTIFICATE_PASSWORD`
- Tauri updater artifacts: `TAURI_SIGNING_PRIVATE_KEY`,
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`

Without these secrets the workflow still produces unsigned draft builds. CI also
runs a `desktop-build` job on Ubuntu, macOS, and Windows that compiles the app
with `pnpm tauri build --debug --no-bundle` on every pull request.

## License

Copyright (C) 2026 k.rmc-8.com. GPL-3.0-or-later. See [LICENSE](LICENSE).
