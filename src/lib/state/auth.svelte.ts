import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { toAppError, type AppError } from "$lib/domain/errors";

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
  | "restoring"
  | "starting"
  | "waiting"
  | "exchanging"
  | "signingIn"
  | "ready"
  | "error";

export type AuthErrorState = AppError;

export const auth = $state<{
  status: AuthStatus;
  account: AccountSummary | null;
  error: AuthErrorState | null;
  selection: number;
}>({
  status: "idle",
  account: null,
  error: null,
  selection: 0,
});

export const accountList = $state<{ items: AccountSummary[] }>({
  items: [],
});

export async function loadAccounts(): Promise<void> {
  if (!isTauriRuntime()) return;
  try {
    accountList.items = await invoke<AccountSummary[]>("list_accounts");
  } catch {
    // Keep the last known list; the account dialog still shows errors.
  }
}

let unlisten: UnlistenFn | null = null;
let listenerSetup: Promise<void> | null = null;

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function isAuthInProgress(status: AuthStatus = auth.status): boolean {
  return (
    status === "restoring" ||
    status === "starting" ||
    status === "waiting" ||
    status === "exchanging" ||
    status === "signingIn"
  );
}

function fail(error: unknown, fallbackCode: string): void {
  auth.status = "error";
  auth.error = toAppError(error, fallbackCode);
}

function restoreOrFail(
  previous: AccountSummary | null,
  error: unknown,
  fallbackCode: string,
): void {
  if (previous) {
    auth.account = previous;
    auth.status = "ready";
    auth.error = toAppError(error, fallbackCode);
    return;
  }
  fail(error, fallbackCode);
}

// While adding another account over OAuth, keep the current account so a failed
// or cancelled flow restores it instead of leaving the app signed out.
let pendingPreviousAccount: AccountSummary | null = null;
let oauthFlowActive = false;
let passwordFlow = 0;

export async function cancelAuthAttempt(): Promise<void> {
  if (pendingPreviousAccount) {
    const previous = pendingPreviousAccount;
    pendingPreviousAccount = null;
    oauthFlowActive = false;
    passwordFlow += 1;
    auth.account = previous;
    auth.status = "ready";
    auth.error = null;
    return;
  }
  await signOut();
}

async function handleCallback(payload: OAuthCallbackPayload): Promise<void> {
  if (!oauthFlowActive) return;
  oauthFlowActive = false;
  if (payload.error) {
    const previous = pendingPreviousAccount;
    pendingPreviousAccount = null;
    const error = {
      code: "callbackDenied",
      detail: payload.errorDescription ?? payload.error,
    };
    if (previous) {
      auth.account = previous;
      auth.status = "ready";
      auth.error = error;
      return;
    }
    auth.status = "error";
    auth.error = error;
    return;
  }

  auth.status = "exchanging";
  auth.error = null;

  try {
    const account = await invoke<AccountSummary>("oauth_complete", {
      callback: payload,
    });
    pendingPreviousAccount = null;
    auth.account = account;
    auth.status = "ready";
    auth.selection += 1;
    await loadAccounts();
  } catch (error) {
    const previous = pendingPreviousAccount;
    pendingPreviousAccount = null;
    auth.account = null;
    restoreOrFail(previous, error, "callback");
  }
}

async function restoreAccount(): Promise<void> {
  if (auth.status === "idle") {
    auth.status = "restoring";
  }
  try {
    const account = await invoke<AccountSummary | null>(
      "oauth_current_account",
    );
    if (account) {
      auth.account = account;
      auth.status = "ready";
    } else if (auth.status === "restoring") {
      auth.status = "idle";
    }
  } catch {
    if (auth.status === "restoring") {
      auth.status = "idle";
    }
  }
  await loadAccounts();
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
      auth.error = toAppError(error, "initFailed");
    }
  })();

  return listenerSetup;
}

export async function signIn(): Promise<void> {
  if (!isTauriRuntime()) {
    auth.status = "error";
    auth.error = { code: "missingTauri" };
    return;
  }

  await initAuthListener();
  const previous = auth.status === "ready" ? auth.account : null;
  pendingPreviousAccount = previous;
  oauthFlowActive = true;
  auth.status = "starting";
  auth.error = null;

  try {
    const authorizationUrl = await invoke<string>("oauth_start");
    auth.status = "waiting";
    await openUrl(authorizationUrl);
  } catch (error) {
    oauthFlowActive = false;
    pendingPreviousAccount = null;
    restoreOrFail(previous, error, "authorize");
  }
}

export async function signInWithPassword(
  identifier: string,
  password: string,
): Promise<void> {
  if (!isTauriRuntime()) {
    auth.status = "error";
    auth.error = { code: "missingTauri" };
    return;
  }

  await initAuthListener();
  const flow = ++passwordFlow;
  const previous = auth.status === "ready" ? auth.account : null;
  auth.status = "signingIn";
  auth.error = null;

  try {
    const account = await invoke<AccountSummary>("password_login", {
      identifier,
      password,
    });
    if (flow !== passwordFlow) {
      if (previous) {
        try {
          await invoke("switch_account", { did: previous.did });
        } catch {
          // Keep the local session if reverting the backend fails.
        }
        auth.account = previous;
        auth.status = "ready";
      }
      return;
    }
    auth.account = account;
    auth.status = "ready";
    auth.selection += 1;
    await loadAccounts();
  } catch (error) {
    if (flow === passwordFlow) {
      restoreOrFail(previous, error, "passwordLogin");
    }
  }
}

export async function switchAccount(did: string): Promise<void> {
  if (!isTauriRuntime()) return;
  const previousStatus = auth.status;
  auth.error = null;
  try {
    const account = await invoke<AccountSummary>("switch_account", { did });
    auth.account = account;
    auth.status = "ready";
    auth.selection += 1;
    await loadAccounts();
  } catch (error) {
    auth.error = toAppError(error, "switchAccount");
    auth.status =
      previousStatus === "ready" || previousStatus === "restoring"
        ? "ready"
        : "idle";
  }
}

export async function removeAccount(did: string): Promise<void> {
  if (!isTauriRuntime()) return;
  auth.error = null;
  try {
    await invoke("remove_account", { did });
    if (auth.account?.did === did) {
      auth.account = null;
      auth.status = "idle";
    }
    await loadAccounts();
  } catch (error) {
    auth.error = toAppError(error, "notAuthenticated");
  }
}

export async function refreshSession(silent = false): Promise<void> {
  if (!isTauriRuntime()) return;
  if (!silent) auth.error = null;
  try {
    const account = await invoke<AccountSummary>("refresh_session");
    auth.account = account;
    await loadAccounts();
  } catch (error) {
    if (!silent) fail(error, "sessionRefresh");
  }
}

export async function signOut(): Promise<void> {
  pendingPreviousAccount = null;
  oauthFlowActive = false;
  passwordFlow += 1;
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
  await loadAccounts();
}

export function disposeAuthListener(): void {
  unlisten?.();
  unlisten = null;
  listenerSetup = null;
}
