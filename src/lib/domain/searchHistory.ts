/** Maximum number of recent search queries kept per account. */
export const SEARCH_HISTORY_LIMIT = 10;

/** Maximum number of saved searches kept per account. */
export const SAVED_SEARCH_LIMIT = 20;

/** Trim and collapse whitespace so duplicate queries compare equal. */
export function normalizeSearchQuery(query: string): string {
  return query.trim().replace(/\s+/g, " ");
}

function queryKey(query: string): string {
  return normalizeSearchQuery(query).toLowerCase();
}

/** Move a query to the front of the recent list, dropping older duplicates. */
export function addRecentQuery(
  history: readonly string[],
  query: string,
): string[] {
  const normalized = normalizeSearchQuery(query);
  if (!normalized) return [...history];
  const key = queryKey(normalized);
  return [
    normalized,
    ...history.filter((item) => queryKey(item) !== key),
  ].slice(0, SEARCH_HISTORY_LIMIT);
}

/** Add a query to the saved list without reordering existing entries. */
export function addSavedQuery(
  saved: readonly string[],
  query: string,
): string[] {
  const normalized = normalizeSearchQuery(query);
  if (!normalized) return [...saved];
  const key = queryKey(normalized);
  if (saved.some((item) => queryKey(item) === key)) return [...saved];
  return [...saved, normalized].slice(-SAVED_SEARCH_LIMIT);
}

/** Parse a stored query list, ignoring malformed or duplicate entries. */
export function parseStoredQueries(
  raw: string | null,
  limit = SEARCH_HISTORY_LIMIT,
): string[] {
  if (!raw) return [];
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    const seen = new Set<string>();
    const result: string[] = [];
    for (const item of parsed) {
      if (typeof item !== "string") continue;
      const normalized = normalizeSearchQuery(item);
      if (!normalized) continue;
      const key = queryKey(normalized);
      if (seen.has(key)) continue;
      seen.add(key);
      result.push(normalized);
      if (result.length >= limit) break;
    }
    return result;
  } catch {
    return [];
  }
}
