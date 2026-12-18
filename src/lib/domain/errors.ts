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
