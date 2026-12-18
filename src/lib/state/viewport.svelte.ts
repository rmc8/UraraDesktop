import { isCompactLayout, isNarrowLayout } from "$lib/domain/responsive";

const initialWidth = typeof window === "undefined" ? 1280 : window.innerWidth;

export const viewport = $state({
  width: initialWidth,
  compact: isCompactLayout(initialWidth),
  narrow: isNarrowLayout(initialWidth),
});

function applyWidth(width: number): void {
  viewport.width = width;
  viewport.compact = isCompactLayout(width);
  viewport.narrow = isNarrowLayout(width);
}

/** Tracks the window width so layouts can adapt to tablet-sized viewports. */
export function initViewport(): () => void {
  if (typeof window === "undefined") return () => {};
  applyWidth(window.innerWidth);
  const onResize = () => applyWidth(window.innerWidth);
  window.addEventListener("resize", onResize);
  return () => window.removeEventListener("resize", onResize);
}
