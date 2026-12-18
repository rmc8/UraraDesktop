import { parseStoredDraft, type StoredDraft } from "$lib/domain/composeModel";

export interface ScheduledPost {
  id: string;
  /** Epoch milliseconds when the post becomes due. */
  dueAt: number;
  draft: StoredDraft;
  /** Last publish error; items with an error are not retried automatically. */
  error?: string | null;
}

export function parseScheduledPosts(raw: string | null): ScheduledPost[] {
  if (!raw) return [];
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    const items: ScheduledPost[] = [];
    for (const value of parsed) {
      if (!value || typeof value !== "object") continue;
      const data = value as Record<string, unknown>;
      if (typeof data.id !== "string" || !data.id) continue;
      if (typeof data.dueAt !== "number" || !Number.isFinite(data.dueAt)) {
        continue;
      }
      const draft = parseStoredDraft(JSON.stringify(data.draft ?? {}));
      items.push({
        id: data.id,
        dueAt: data.dueAt,
        draft,
        error: typeof data.error === "string" ? data.error : null,
      });
    }
    return items;
  } catch {
    return [];
  }
}

export function scheduledDraftHasContent(draft: StoredDraft): boolean {
  return (
    draft.text.trim().length > 0 ||
    (draft.images?.length ?? 0) > 0 ||
    Boolean(draft.poll?.options?.length)
  );
}

/** Value format accepted by `<input type="datetime-local">` in local time. */
export function formatScheduleInput(date: Date): string {
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

export function parseScheduleInput(value: string): number | null {
  const trimmed = value.trim();
  if (!trimmed) return null;
  const time = new Date(trimmed).getTime();
  return Number.isFinite(time) ? time : null;
}

export function isScheduledDue(post: ScheduledPost, now: number): boolean {
  return !post.error && post.dueAt <= now;
}
