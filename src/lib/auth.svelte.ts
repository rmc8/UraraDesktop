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

export interface AuthErrorState {
  code: string;
  detail?: string;
}

export const auth = $state<{
  status: AuthStatus;
  account: AccountSummary | null;
  error: AuthErrorState | null;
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

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function readStructuredError(value: unknown): AuthErrorState | null {
  if (!isRecord(value) || typeof value.code !== "string") return null;
  return {
    code: value.code,
    detail: typeof value.detail === "string" ? value.detail : undefined,
  };
}

function toAuthError(error: unknown, fallbackCode: string): AuthErrorState {
  const structured = readStructuredError(error);
  if (structured) return structured;

  if (error instanceof Error) {
    return { code: fallbackCode, detail: error.message };
  }

  if (typeof error === "string") {
    try {
      const parsed: unknown = JSON.parse(error);
      const fromJson = readStructuredError(parsed);
      if (fromJson) return fromJson;
    } catch {
      // Plain string, not a serialized error payload.
    }
    return { code: fallbackCode, detail: error };
  }

  return { code: fallbackCode };
}

function fail(error: unknown, fallbackCode: string): void {
  auth.status = "error";
  auth.error = toAuthError(error, fallbackCode);
}

async function handleCallback(payload: OAuthCallbackPayload): Promise<void> {
  if (payload.error) {
    auth.status = "error";
    auth.error = {
      code: "callbackDenied",
      detail: payload.errorDescription ?? payload.error,
    };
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
    fail(error, "callback");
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
      auth.error = toAuthError(error, "initFailed");
    }
  })();

  return listenerSetup;
}

export async function signIn(handle: string): Promise<void> {
  if (!isTauriRuntime()) {
    auth.status = "error";
    auth.error = { code: "missingTauri" };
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
    fail(error, "authorize");
  }
}

export async function verifyProfile(): Promise<void> {
  if (!isTauriRuntime()) return;
  auth.error = null;
  try {
    auth.account = await invoke<AccountSummary>("oauth_refresh_profile");
  } catch (error) {
    fail(error, "profile");
  }
}

export async function signOut(): Promise<void> {
  try {
    if (isTauriRuntime()) {
      await invoke("oauth_logout");
    }
  } catch (error) {
    fail(error, "revoke");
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
