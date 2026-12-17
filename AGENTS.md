# AGENTS.md

- Frontend (pnpm) is UI only; put network, AT Protocol, OAuth, and DPoP logic in Rust (cargo) behind Tauri commands.
- ATrium (`atrium-oauth`, `atrium-api`, `atrium-identity`) owns OAuth 2.1 / PAR / PKCE / DPoP and `Agent` calls; see `src-tauri/src/auth.rs`; register new commands in `src-tauri/src/lib.rs`.
- The OAuth loopback listener binds `127.0.0.1:<random>/callback` once per app run against a single `OAuthClient`.
- Sessions and DPoP keys are memory-only; move them to the OS keychain (Keychain / Credential Manager / Secret Service) before release.
- No hardcoded user-facing text: target 7 locales (`en`, `ja`, `de`, `es`, `fr`, `ko`, `pt`); return structured error codes from Rust and localize in the frontend.
- Urara palette tokens use `--u-*` in `src/app.css` to avoid collisions with shadcn-svelte tokens. Add shadcn components via CLI; do not edit `src/lib/components/ui/` by hand.
- Theme switching uses `data-theme="light|dark"` on `<html>` (`src/lib/theme.svelte.ts`).
- Keep `version` in `package.json` and `src-tauri/tauri.conf.json` in sync; identifier `com.rmc8.desktop.urara`; pnpm pinned to `12.29.0`.
- `../Urara` is a separate Android codebase; do not bundle Bluesky trademarks or proprietary assets.
