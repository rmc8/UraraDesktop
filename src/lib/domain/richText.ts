import type { PostFacet } from "$lib/domain/post";

export interface RichTextSegment {
  text: string;
  facet?: PostFacet;
}

/** Splits post text into plain and facet-annotated segments. */
export function splitRichText(
  text: string,
  facets?: PostFacet[] | null,
): RichTextSegment[] {
  if (!text) return [];
  if (!facets?.length) return [{ text }];

  const sorted = facets
    .filter(
      (facet) =>
        Number.isFinite(facet.start) &&
        Number.isFinite(facet.end) &&
        facet.start >= 0 &&
        facet.end > facet.start &&
        facet.start < text.length,
    )
    .sort((a, b) => a.start - b.start || a.end - b.end);

  const segments: RichTextSegment[] = [];
  let cursor = 0;
  for (const facet of sorted) {
    const start = Math.max(cursor, facet.start);
    const end = Math.min(text.length, facet.end);
    if (end <= start) continue;
    if (start > cursor) segments.push({ text: text.slice(cursor, start) });
    segments.push({ text: text.slice(start, end), facet });
    cursor = end;
  }
  if (cursor < text.length) segments.push({ text: text.slice(cursor) });
  return segments;
}
