# AGENTS.md

## Commands
| Task | Command |
|------|---------|
| Type check | `pnpm check` |
| Frontend tests | `pnpm test` |
| Build frontend | `pnpm build` |
| Desktop dev (UI port 1420) | `pnpm tauri dev` |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` |

## External References
| Need | File |
|------|------|
| Setup, stack, auth flow | `README.md` |
| Test credentials template | `.example.env` |
| Design tokens | `src/app.css` |
| Translations | `src/lib/i18n/*.ts` |

## Key Conventions
- Never commit `.env` or real credentials; `.example.env` holds placeholders for manual/QA test accounts only.
- Frontend (pnpm) is UI only; put network, AT Protocol, OAuth, and DPoP logic in Rust (cargo) behind Tauri commands.
- ATrium (`atrium-oauth`, `atrium-api`, `atrium-identity`) owns OAuth 2.1 / PAR / PKCE / DPoP and `Agent` calls; see `src-tauri/src/auth.rs`; register new commands in `src-tauri/src/lib.rs`.
- The OAuth loopback listener binds `127.0.0.1:<random>/callback` once per app run against a single `OAuthClient`.
- Login is handle-less: `oauth_start` authorizes against the Bluesky entryway (`https://bsky.social`), whose page collects the account handle. This covers bsky.social accounts; custom PDS accounts would need an explicit handle/PDS input.
- Optional app-password login for manual QA: the account dialog toggle calls `password_login`; `ViewerAgent` (`src-tauri/src/viewer.rs`) wraps OAuth and `CredentialSession` agents behind the same XRPC methods. Password sessions stay in memory only (not persisted in the keychain); use test accounts from `.env`.
- OAuth requires the Tauri runtime (`isTauriRuntime()`); the browser preview shows a disabled login with a `pnpm tauri dev` notice.
- OAuth sessions and DPoP keys persist per DID in the OS keychain via `KeychainSessionStore` (`src-tauri/src/session_store.rs`; keyring service `com.rmc8.desktop.urara`, user `oauth-accounts`, also stores summaries and the active DID; legacy `oauth-session` is migrated on read). Never call the real keychain from tests. If keychain access fails (locked keychain, bare dev binary), the store keeps all accounts in memory for the run and logs a warning instead of failing sign-in. `AuthService::initialize` loads the account directory and restores only the active OAuth account; `initAuthListener()` runs once from `src/routes/+layout.svelte` so restoration works in every layout (`auth.status === "restoring"` while waiting).
- Account switching: the account dialog lists saved accounts (`list_accounts`) with switch (`switch_account`, lazily restores the OAuth agent) and remove (`remove_account`, revokes + deletes). `oauth_logout` signs out active only and keeps saved sessions for switching. `auth.selection` in `src/lib/auth.svelte.ts` increments on sign-in/switch and `+page.svelte` reloads feeds and restarts the stream from it.
- Session refresh: `ATrium` refreshes OAuth tokens on invalid-token 401 responses (persisting the rotated session via `KeychainSessionStore::set`) and app-password tokens on `ExpiredToken`; `ViewerAgent::refresh_session` forces a password `refreshSession` and validates OAuth via `getSession`. `refresh_session` command + dialog button refresh manually, and `+page.svelte` calls it silently every 15 minutes while visible.
- No hardcoded user-facing text: use `t(key, params)` from `src/lib/i18n.svelte.ts` and add every key to all 7 catalogs (`en`, `ja`, `de`, `es`, `fr`, `ko`, `pt`). Locale detection/persistence (`urara-desktop.locale`) and `<html lang>` live there; demo content/times in `src/lib/demo.ts` are localized too.
- Rust `AppError` serializes `{ code, detail }`; the frontend renders `t("auth.error.<code>", { detail })`. Add translation keys instead of localizing error text in Rust; keep `detail` technical. The loopback callback page localizes via `Accept-Language`.
- Urara palette tokens use `--u-*` in `src/app.css`; keep `--u-ink-muted` / `--u-ink-faint` at 4.5:1 contrast on every surface. No hue gradients, glows, or colored shadows; 4px spacing grid; type sizes 12/14/16/18/20.
- Fonts: `Geist Variable` for Latin plus `Noto Sans JP Variable` for Japanese via Fontsource (`src/app.css`); CJK copy needs `<html lang>` set.
- Theme switching uses `data-theme="light|dark"` on `<html>` (`src/lib/theme.svelte.ts`).
- `src/lib/timelineLifecycle.svelte.ts` (`initTimelineLifecycle(preview)`, called once from `+page.svelte`) wires account selection to timeline loading, stream start/restart, 15-minute session refresh, and 20-second polling/focus refresh.
- Timeline data flows through `src-tauri/src/timeline.rs` (`get_timeline` takes a `TimelineFeed` JSON object: `{kind:"following"}`, `{kind:"discover"}`, `{kind:"bookmarks"}`, or `{kind:"feed", uri}` where `uri` starts with `at://`). Following uses `app.bsky.feed.getTimeline`, Discover uses `app.bsky.feed.getFeed` with the Bluesky Discover feed URI, Bookmarks uses `app.bsky.bookmark.getBookmarks` and marks posts bookmarked, and custom feeds use `app.bsky.feed.getFeed`. `list_saved_feeds` extracts `SavedFeedsPrefV2` / legacy saved feeds (excluding Discover) and resolves titles via `getFeedGenerators`. Only `http`/`https` embed/image URLs reach the frontend; malformed records are skipped. `src/lib/timeline.svelte.ts` keeps state per slot: single-layout tabs use `timelineFor(feed)`, deck columns use per-column-id slots (`syncDeckColumns`, `timelineForColumn(id)`, `loadColumnTimeline(id)`); `TimelineLoadMore.svelte` takes `feed` or `columnId` and auto-loads older pages with an IntersectionObserver (manual retry only on error). Live Following updates come from Jetstream v2 over WebSocket in `src-tauri/src/stream.rs`: it loads followed DIDs via `getFollows`, filters `app.bsky.feed.post` create commits, hydrates them with `getPosts`, and emits `timeline-new-posts` (reconnects with backoff; refreshes follows every 5 min; stopped on sign-out). The stream event prepends unseen posts to every ready Following slot. `+page.svelte` polls `refreshAllTimelines()` every 20s while visible and on window focus (prepends unseen posts without touching cursors). Browser preview uses demo data via `src/lib/demo.ts`.
- Layout modes live in `src/lib/layout.svelte.ts` (`urara-desktop.layout`): `single` and `deck`. There is no top bar; the layout label/toggle live in `Sidebar.svelte` / `LayoutToggle.svelte`. Single has a fixed tabs column header and a top Composer. Deck columns are persisted in `src/lib/deck.svelte.ts` (`urara-desktop.deck`, `{id, kind: "following" | "discover" | "bookmarks" | "feed", target?, title?}`, default Following/Discover/Bookmarks; fixed 340px width, horizontal scroll). `DeckView.svelte` composes `DeckColumn.svelte` (one independent state per column, column menu refresh/move/remove, no in-column Composer) and `DeckAddColumnDialog.svelte` (picker using `savedFeeds.svelte.ts` (`list_saved_feeds`) plus built-in kinds not yet present), and ends with the add-column card. `Sidebar.svelte`'s compose button opens `ComposerDialog.svelte` (shared `Composer.svelte` with `framed={false}`); single layout keeps its inline Composer. The account/login dialog opens from the sidebar account row (`Sidebar.svelte` + `LoginPanel plain`), so both layouts can connect; `RightRail.svelte` holds search and shortcuts only.
- Icons: import Lucide components directly (`@lucide/svelte/icons/<name>`); global `size: 16` / `strokeWidth: 1.5` are set in `src/routes/+layout.svelte`. Do not add a string-key icon wrapper. Use `data-icon="inline-start"` on icons inside `Button`.
- In-app brand marks: `UraraLogo.svelte` (monochrome `currentColor`, traced from `../Urara/docs/images/urara_logo_traced_monochrome.svg`) and `StandardSiteLogo.svelte`. Do not use raster logos in the UI; they must follow theme color.
- Raster app icons and favicons come from `../Urara`. Run `scripts/generate-icons.sh` to rebuild every set from `../Urara/docs/images/urara_logo.jpeg` (tailored sources in `src-tauri/icons/source/`: macOS padded squircle tile, square iOS/Windows icon, Android adaptive foreground/background/monochrome). Keep the `tauri.conf.json`-listed desktop icons plus `icons/android/`, `icons/ios/`, and `icons/source/`; delete Square/Store logo extras.
- Add shadcn-svelte components via `pnpm dlx shadcn-svelte@latest add <name> --yes`; do not edit `src/lib/components/ui/` by hand. Use `cn()` for conditional classes and flex `gap-*` instead of `space-y-*`.
- Frontend unit tests use Vitest + jsdom (`pnpm test`, config in `vitest.config.ts`); keep storage/state helpers testable without a Tauri runtime.
- Keep `version` in `package.json` and `src-tauri/tauri.conf.json` in sync; identifier `com.rmc8.desktop.urara`; pnpm pinned to `12.29.0`.
- `../Urara` is a separate Android codebase; do not bundle Bluesky trademarks or proprietary assets.
