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

- Never commit `.env` or real credentials. Use the third test account only for non-visible verification (DM/backend checks), never in visible UI, logs, screenshots, or commits.
- Frontend (pnpm) is UI only. Put network, AT Protocol, OAuth, DPoP, and chat logic in Rust behind Tauri commands registered in `src-tauri/src/lib.rs`. ATrium owns OAuth and XRPC (`src-tauri/src/auth/mod.rs`, `src-tauri/src/atproto/viewer.rs`). Chat XRPC calls must use `api_with_proxy(did:web:api.bsky.chat, AtprotoServiceType::BskyChat)`.
- Sessions/DPoP keys persist per DID in the OS keychain via `KeychainSessionStore` (`session_store.rs`); never call the real keychain from tests. Password sessions stay in memory only. Debug builds auto-login `.env` accounts via `dev_login.rs` (`URARA_ENV_FILE` overrides the path), logging only counts. The browser preview disables Tauri-dependent auth.
- Accounts: `switch_account` / `remove_account` / `oauth_logout`; `auth.selection` increments on sign-in/switch and triggers timeline reloads, stream restarts, and state resets in `timelineLifecycle.svelte.ts`.
- No hardcoded user-facing text: use `t(key, params)` and add every key to all 7 catalogs (`en`, `ja`, `de`, `es`, `fr`, `ko`, `pt`). Rust `AppError` serializes `{ code, detail }`; add `auth.error.<code>` translations instead of localizing Rust errors. Keep demo strings in `demo.ts` localized.
- Styling: Urara tokens live as `--u-*` in `src/app.css`; keep `--u-ink-muted` / `--u-ink-faint` at 4.5:1 contrast. No hue gradients/glows/colored shadows; 4px spacing grid; type sizes 12/14/16/18/20. Use `cn()` and flex `gap-*` (not `space-y-*`). Theme/accent/font scale state lives in `theme.svelte.ts`; fonts via Fontsource (`Geist Variable`, `Noto Sans JP Variable`, `Noto Sans KR Variable`).
- Icons: import Lucide directly (`@lucide/svelte/icons/<name>`); global size 16 / stroke 1.5. Use `data-icon="inline-start"` inside `Button`. Do not add string-key icon wrappers.
- Layout: `src/lib/domain/` holds pure models/helpers/transitions (no Tauri or Svelte state), `src/lib/api/` wraps Tauri `invoke`/`listen` commands, `src/lib/state/` holds `*.svelte.ts` feature state and orchestration, and `src/lib/components/<feature>/` groups UI (`app`, `compose`, `deck`, `embeds`, `notifications`, `profile`, `messages`, `search`, `thread`, `post`, `brand`). Components import pure types/helpers from `domain/`, not from state. State modules should use `api/` for Tauri calls rather than importing `@tauri-apps/api` directly, and avoid importing sibling feature state; deck column state uses `state/columnRegistry.ts` and deck dialog/focus state lives in `state/deckUi.svelte.ts`. Rust lives under `src-tauri/src/{auth,atproto}/` with `lib.rs`, `error.rs`, and `desktop.rs` at the crate root.
- Components: add shadcn-svelte via `pnpm dlx shadcn-svelte@latest add <name> --yes`; never edit `src/lib/components/ui/` by hand. Large components stay in focused same-package files. Brand marks must be monochrome (`UraraLogo.svelte`, `StandardSiteLogo.svelte`); raster app icons/favicons come from `../Urara` via `scripts/generate-icons.sh`. Do not bundle Bluesky trademarks or proprietary assets.
- State: feature state lives in `$state` modules (`timeline`, `timelineStream`, `deck`, `deckUi`, `navigation`, `notifications`, `profile`, `search`, `thread`, `chat`, `compose`, `postActions`, etc.) and is cleared/reset on account changes by `timelineLifecycle.svelte.ts`. Keep storage/state helpers testable without a Tauri runtime (Vitest + jsdom).
- Svelte pitfalls: never create/mutate state inside `$derived` (`state_unsafe_mutation`). Deduplicate posts by id before keyed `{#each}` rendering. Reset slot state objects in place; changing their identity can leave components holding stale state. Avoid bare local `state` variable names.
- Layout/deck: `layout.svelte.ts` stores `single` | `deck` (`urara-desktop.layout`). Deck columns persist per account (`urara-desktop.deck.<did>`) via `deck.svelte.ts`; switch with `switchDeckAccount(did)` and include `auth.selection` in column keys. Single layout has tabs + inline composer; deck columns render through `DeckView`/`DeckColumn`. Feed column menus toggle reply/repost filters via `updateColumnSettings`; search columns persist their last query through `setColumnTitle` and restore it in `SearchColumn.svelte`. Keep `DeckAddColumnDialog`, manage, and column-settings dialogs mounted once in `+page.svelte`.
- Dialogs share `settingsDialogClass("small" | "medium" | "large")` (`src/lib/domain/dialogSize.ts`: fixed 55vh / 72vh / 80vh frames) with a scrollable body (`min-h-0 flex-1 overflow-y-auto`).
- Keyboard shortcuts (`shortcuts.svelte.ts`): `⌘K`/`Ctrl+K` search, `C` composer, `G` + `H`/`N`/`M` navigation, `1`–`9` deck column focus, `[`/`]` previous/next column (match `event.code` for JIS layouts), `J`/`K` next/previous post (highlight state in `postFocus.svelte.ts`, target `[data-post-id]` from `PostCard`), `?` shortcuts dialog. Ignore plain keys in editable fields or while a dialog is open; `RightRail.svelte` renders the same list.
- Desktop shell (`src-tauri/src/desktop.rs`): native menu, tray icon, close-to-tray, and window-state persistence. Menu events are `menu://compose`, `menu://refresh`, `menu://shortcuts`, `menu://appearance`, handled by `menuEvents.svelte.ts`; appearance state is `themeUi` in `theme.svelte.ts`.
- Compose/posts: `state/compose.svelte.ts` + `Composer.svelte` publish via `create_post` (`actions::create_post`, `app.bsky.feed.post` with `via: "Urara Desktop"`, reply root/parent, quote embed, facet detection, optional `tech.tokimeki.poll.poll` record + external embed; polls reject images). `Composer.svelte` persists aimed drafts per account as JSON (images DataURLs, thread state, polls) and warns about missing ALT text. Post actions live in `actions.rs` / `postActions.svelte.ts`; `PostCard.svelte` reads optimistic overlays keyed by post URI. Preserve optimistic updates and revert/target the active account's record.
- Chat: `atproto/chat.rs` exposes reactions (`add_message_reaction` / `remove_message_reaction`), group create/member/name/leave procedures, and includes group chats in list/unread counts; handle-or-DID members are resolved before calls. `state/chat.svelte.ts` owns `reacting`/`actionError` and group actions; `ChatMessageItem`, `NewGroupDialog`, `GroupSettingsDialog` drive the UI. Chat XRPC calls stay on `chat_service_did()` / `chat_group_call!` through `api_with_proxy`.
- Rendering: `RichText.svelte` handles link/mention/tag facets; `PostEmbed`/`EmbedMedia`/`EmbedVideo`/`QuoteEmbed`/`EmbedPoll` cover embeds and external providers (`embedProviders.ts`, `externalPlayer.ts`). Standard.site actions use `standardSiteActions.svelte.ts`. Only `http`/`https` media/avatar URLs reach the frontend.
- Profiles/notifications/search: shared `ProfileTabs.svelte` drives Posts/Media/Replies/Reposts/Likes; `notificationGroups.ts` + `NotificationFilterBar.svelte` handle grouped display/filtering without mutating flat notification state; `navigation.svelte.ts` owns view stack and deck/column routing.
- Keep `version` in `package.json` and `src-tauri/tauri.conf.json` in sync; identifier `com.rmc8.desktop.urara`; pnpm pinned to `12.29.0`. `../Urara` is a separate Android codebase.
