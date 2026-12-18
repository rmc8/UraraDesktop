/** Viewports at or below this width collapse the sidebar to its icon rail. */
export const COMPACT_LAYOUT_MAX_WIDTH = 1179;

/**
 * Viewports at or below this width use single-pane layouts: the right rail is
 * hidden and the messages view shows either the conversation list or the
 * active conversation instead of both side by side.
 */
export const NARROW_LAYOUT_MAX_WIDTH = 1023;

export function isCompactLayout(width: number): boolean {
  return width <= COMPACT_LAYOUT_MAX_WIDTH;
}

export function isNarrowLayout(width: number): boolean {
  return width <= NARROW_LAYOUT_MAX_WIDTH;
}

/**
 * Combines the stored sidebar preference with the current viewport width.
 * Compact (tablet-sized) windows always use the icon rail so the main pane
 * keeps enough room; wider windows honor the user's toggle.
 */
export function sidebarCollapsedFor(
  preferenceCollapsed: boolean,
  width: number,
): boolean {
  return preferenceCollapsed || isCompactLayout(width);
}
