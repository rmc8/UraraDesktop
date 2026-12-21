export interface AppError {
  code: string;
  detail?: string;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function readStructuredError(value: unknown): AppError | null {
  if (!isRecord(value) || typeof value.code !== "string") return null;
  return {
    code: value.code,
    detail: typeof value.detail === "string" ? value.detail : undefined,
  };
}

const ERROR_CODE_KEYS: Record<string, string> = {
  composeEmpty: "compose.empty",
  chatNotFollowedBySender: "chat.error.notFollowedBySender",
  chatMessagesDisabled: "chat.error.messagesDisabled",
  chatBlockedActor: "chat.error.blockedActor",
  chatBlockedSubject: "chat.error.blockedSubject",
  chatRecipientNotFound: "chat.error.recipientNotFound",
  chatAccountSuspended: "chat.error.accountSuspended",
  chatOwnerCannotLeave: "chat.error.ownerCannotLeave",
  chatInsufficientRole: "chat.error.insufficientRole",
  chatConvoLocked: "chat.error.convoLocked",
};

/** Translation key for a code-specific error message, if one is defined. */
export function errorCodeKey(code: string | undefined): string | null {
  if (!code) return null;
  return ERROR_CODE_KEYS[code] ?? null;
}

export function toAppError(error: unknown, fallbackCode: string): AppError {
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
