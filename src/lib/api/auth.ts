import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type { UnlistenFn } from "@tauri-apps/api/event";
import type {
  AccountSummary,
  OAuthCallbackPayload,
} from "$lib/domain/authModel";

export function listAccounts(): Promise<AccountSummary[]> {
  return invoke<AccountSummary[]>("list_accounts");
}

export function completeOAuth(
  callback: OAuthCallbackPayload,
): Promise<AccountSummary> {
  return invoke<AccountSummary>("oauth_complete", { callback });
}

export function currentAccount(): Promise<AccountSummary | null> {
  return invoke<AccountSummary | null>("oauth_current_account");
}

export function startOAuth(): Promise<string> {
  return invoke<string>("oauth_start");
}

export function passwordLogin(
  identifier: string,
  password: string,
): Promise<AccountSummary> {
  return invoke<AccountSummary>("password_login", { identifier, password });
}

export function switchAccount(did: string): Promise<AccountSummary> {
  return invoke<AccountSummary>("switch_account", { did });
}

export function removeAccount(did: string): Promise<void> {
  return invoke("remove_account", { did });
}

export function refreshSession(): Promise<AccountSummary> {
  return invoke<AccountSummary>("refresh_session");
}

export type AuthKind = "oauth" | "password";

export function getAuthKind(): Promise<AuthKind | null> {
  return invoke<AuthKind | null>("get_auth_kind");
}

export function logout(): Promise<void> {
  return invoke("oauth_logout");
}

export function listenOAuthCallback(
  handler: (payload: OAuthCallbackPayload) => void,
): Promise<UnlistenFn> {
  return listen<OAuthCallbackPayload>("oauth-callback", (event) =>
    handler(event.payload),
  );
}
