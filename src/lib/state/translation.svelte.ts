import { translateText } from "$lib/api/translate";
import { toAppError, type AppError } from "$lib/domain/errors";

export interface TranslationEntry {
  status: "loading" | "ready" | "error";
  text?: string;
  error?: AppError;
}

export const translationState = $state<{
  entries: Record<string, TranslationEntry>;
}>({ entries: {} });

function entryKey(postId: string, targetLang: string): string {
  return `${postId}::${targetLang}`;
}

export function translationFor(
  postId: string,
  targetLang: string,
): TranslationEntry | undefined {
  return translationState.entries[entryKey(postId, targetLang)];
}

export async function translatePost(
  postId: string,
  text: string,
  targetLang: string,
): Promise<void> {
  const key = entryKey(postId, targetLang);
  const existing = translationState.entries[key];
  if (existing?.status === "loading" || existing?.status === "ready") return;
  const trimmed = text.trim();
  if (!trimmed) return;
  translationState.entries[key] = { status: "loading" };
  try {
    const translated = await translateText(trimmed, targetLang);
    translationState.entries[key] = { status: "ready", text: translated };
  } catch (error) {
    translationState.entries[key] = {
      status: "error",
      error: toAppError(error, "translate"),
    };
  }
}

export function clearTranslations(): void {
  translationState.entries = {};
}
