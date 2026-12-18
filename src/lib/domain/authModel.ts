export interface AccountSummary {
  did: string;
  handle: string;
  displayName?: string | null;
  avatar?: string | null;
  description?: string | null;
}

export interface OAuthCallbackPayload {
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
