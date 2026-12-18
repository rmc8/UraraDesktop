import { errorCodeKey, type AppError } from "$lib/domain/errors";
import { t } from "$lib/state/i18n.svelte";

/**
 * Format an error for display. Known error codes use their own translation;
 * everything else falls back to the caller's key with the technical detail.
 */
export function errorText(
  baseKey: string,
  error: AppError | null | undefined,
): string {
  const key = errorCodeKey(error?.code);
  if (key) return t(key);
  return t(baseKey, { detail: error?.detail ?? "" });
}
