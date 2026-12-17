import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";

export interface AccountSummary {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  description?: string | null;
}

interface OAuthCallbackPayload {
  code: string | null;
  state: string | null;
  iss: string | null;
  error: string | null;
  errorDescription: string | null;
}

export type AuthStatus =
  | "idle"
  | "starting"
  | "waiting"
  | "exchanging"
  | "ready"
  | "error";

export const auth = $state<{
  status: AuthStatus;
  account: AccountSummary | null;
  error: string | null;
}>({
  status: "idle",
  account: null,
  error: null,
});

let unlisten: UnlistenFn | null = null;
let listenerSetup: Promise<void> | null = null;

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function describeError(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }
  if (typeof error === "string") {
    return error;
  }
  return JSON.stringify(error);
}

function fail(error: unknown): void {
  auth.status = "error";
  auth.error = describeError(error);
}

async function handleCallback(payload: OAuthCallbackPayload): Promise<void> {
  if (payload.error) {
    auth.status = "error";
    auth.error =
      payload.errorDescription ?? `認可が拒否されました (${payload.error})`;
    return;
  }

  auth.status = "exchanging";
  auth.error = null;

  try {
    const account = await invoke<AccountSummary>("oauth_complete", {
      callback: payload,
    });
    auth.account = account;
    auth.status = "ready";
  } catch (error) {
    auth.account = null;
    fail(error);
  }
}

async function restoreAccount(): Promise<void> {
  try {
    const account = await invoke<AccountSummary | null>(
      "oauth_current_account",
    );
    if (account) {
      auth.account = account;
      auth.status = "ready";
    }
  } catch {
    // No active session yet; the user can sign in from the login panel.
  }
}

export async function initAuthListener(): Promise<void> {
  if (!isTauriRuntime() || listenerSetup) {
    return listenerSetup ?? Promise.resolve();
  }

  listenerSetup = (async () => {
    try {
      unlisten = await listen<OAuthCallbackPayload>("oauth-callback", (event) => {
        void handleCallback(event.payload);
      });
      await restoreAccount();
    } catch (error) {
      auth.error = `OAuth の初期化に失敗しました: ${describeError(error)}`;
    }
  })();

  return listenerSetup;
}

export async function signIn(handle: string): Promise<void> {
  if (!isTauriRuntime()) {
    auth.status = "error";
    auth.error =
      "OAuth ログインは Tauri デスクトップアプリで実行してください（pnpm tauri dev）";
    return;
  }

  await initAuthListener();
  auth.status = "starting";
  auth.error = null;

  try {
    const authorizationUrl = await invoke<string>("oauth_start", { handle });
    auth.status = "waiting";
    await openUrl(authorizationUrl);
  } catch (error) {
    fail(error);
  }
}

export async function verifyProfile(): Promise<void> {
  if (!isTauriRuntime()) return;
  auth.error = null;
  try {
    auth.account = await invoke<AccountSummary>("oauth_refresh_profile");
  } catch (error) {
    fail(error);
  }
}

export async function signOut(): Promise<void> {
  try {
    if (isTauriRuntime()) {
      await invoke("oauth_logout");
    }
  } catch (error) {
    fail(error);
    return;
  }
  auth.account = null;
  auth.error = null;
  auth.status = "idle";
}

export function disposeAuthListener(): void {
  unlisten?.();
  unlisten = null;
  listenerSetup = null;
}
