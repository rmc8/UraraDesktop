/**
 * Whether an element is actually rendered (not inside a `display: none` or
 * `visibility: hidden` subtree). Used to pause background work in retained
 * home layouts while the other layout is shown.
 */
export function isRendered(node: Element | null | undefined): boolean {
  if (!node) return false;
  const style = getComputedStyle(node);
  if (
    style.display === "none" ||
    style.visibility === "hidden" ||
    style.visibility === "collapse"
  ) {
    return false;
  }
  if (typeof node.checkVisibility === "function" && !node.checkVisibility()) {
    return false;
  }
  return true;
}
