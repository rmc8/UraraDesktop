import { deck, moveColumnTo } from "$lib/deck.svelte";

export interface DeckDragState {
  columnId: string | null;
  dropIndex: number | null;
  dropX: number | null;
}

export const deckDrag = $state<DeckDragState>({
  columnId: null,
  dropIndex: null,
  dropX: null,
});

const DRAG_THRESHOLD_PX = 4;
const EDGE_SCROLL_ZONE_PX = 48;
const EDGE_SCROLL_SPEED_PX = 12;

interface DragSession {
  columnId: string;
  pointerId: number;
  startX: number;
  startY: number;
  clientX: number;
  clientY: number;
  active: boolean;
  scroller: HTMLElement;
  originElement: HTMLElement | null;
  handle: HTMLElement;
  frame: number | null;
}

let session: DragSession | null = null;

/** Count how many column centers sit left of the pointer. */
export function insertionIndex(
  centers: readonly number[],
  pointerX: number,
): number {
  let index = 0;
  for (const center of centers) {
    if (center < pointerX) index += 1;
  }
  return index;
}

function findColumnElement(
  scroller: HTMLElement,
  columnId: string,
): HTMLElement | null {
  for (const node of scroller.querySelectorAll<HTMLElement>(
    "[data-column-id]",
  )) {
    if (node.dataset.columnId === columnId) return node;
  }
  return null;
}

function updateDropPosition(current: DragSession): void {
  const rect = current.scroller.getBoundingClientRect();
  const columns = [
    ...current.scroller.querySelectorAll<HTMLElement>("[data-column-id]"),
  ]
    .map((node) => ({
      id: node.dataset.columnId ?? "",
      rect: node.getBoundingClientRect(),
    }))
    .filter((item) => item.id !== "" && item.rect.width > 0)
    .sort((a, b) => a.rect.left - b.rect.left);
  const others = columns.filter((item) => item.id !== current.columnId);
  if (others.length === 0) {
    deckDrag.dropIndex = null;
    deckDrag.dropX = null;
    return;
  }
  const centers = others.map((item) => item.rect.left + item.rect.width / 2);
  const index = insertionIndex(centers, current.clientX);
  const edge =
    index < others.length
      ? others[index]!.rect.left
      : others[others.length - 1]!.rect.right;
  deckDrag.dropIndex = index;
  deckDrag.dropX = edge - rect.left + current.scroller.scrollLeft;
}

function autoScrollTick(): void {
  const current = session;
  if (!current?.active) return;
  const scroller = current.scroller;
  const rect = scroller.getBoundingClientRect();
  let delta = 0;
  if (current.clientX < rect.left + EDGE_SCROLL_ZONE_PX) {
    delta = -EDGE_SCROLL_SPEED_PX;
  } else if (current.clientX > rect.right - EDGE_SCROLL_ZONE_PX) {
    delta = EDGE_SCROLL_SPEED_PX;
  }
  if (delta !== 0) {
    const max = Math.max(0, scroller.scrollWidth - scroller.clientWidth);
    const next = Math.max(0, Math.min(max, scroller.scrollLeft + delta));
    if (next !== scroller.scrollLeft) {
      scroller.scrollLeft = next;
      updateDropPosition(current);
    }
  }
  current.frame = requestAnimationFrame(autoScrollTick);
}

function activate(current: DragSession): void {
  current.active = true;
  deckDrag.columnId = current.columnId;
  document.body.classList.add("deck-dragging");
  current.originElement?.classList.add("deck-column-dragging");
  updateDropPosition(current);
  current.frame = requestAnimationFrame(autoScrollTick);
}

function onPointerMove(event: PointerEvent): void {
  const current = session;
  if (!current || event.pointerId !== current.pointerId) return;
  current.clientX = event.clientX;
  current.clientY = event.clientY;
  if (!current.active) {
    const distance = Math.hypot(
      event.clientX - current.startX,
      event.clientY - current.startY,
    );
    if (distance < DRAG_THRESHOLD_PX) return;
    activate(current);
  }
  updateDropPosition(current);
}

function cleanup(current: DragSession): void {
  window.removeEventListener("pointermove", onPointerMove);
  window.removeEventListener("pointerup", onPointerUp);
  window.removeEventListener("pointercancel", onPointerCancel);
  window.removeEventListener("keydown", onKeyDown);
  if (current.frame !== null) {
    cancelAnimationFrame(current.frame);
    current.frame = null;
  }
  try {
    if (current.handle.hasPointerCapture(current.pointerId)) {
      current.handle.releasePointerCapture(current.pointerId);
    }
  } catch {
    // capture may already be released
  }
  document.body.classList.remove("deck-dragging");
  current.originElement?.classList.remove("deck-column-dragging");
  session = null;
}

function finishDrag(commit: boolean): void {
  const current = session;
  if (!current) return;
  const dropIndex = deckDrag.dropIndex;
  const wasActive = current.active;
  cleanup(current);
  if (commit && wasActive && dropIndex !== null) {
    moveColumnTo(current.columnId, dropIndex);
  }
  deckDrag.columnId = null;
  deckDrag.dropIndex = null;
  deckDrag.dropX = null;
}

function onPointerUp(event: PointerEvent): void {
  if (session && event.pointerId === session.pointerId) finishDrag(true);
}

function onPointerCancel(event: PointerEvent): void {
  if (session && event.pointerId === session.pointerId) finishDrag(false);
}

function onKeyDown(event: KeyboardEvent): void {
  if (event.key !== "Escape") return;
  event.preventDefault();
  finishDrag(false);
}

/** Begin a pointer-driven column reorder from a header drag handle. */
export function startColumnDrag(event: PointerEvent, columnId: string): void {
  if (event.pointerType === "mouse" && event.button !== 0) return;
  if (deck.columns.length < 2) return;
  if (!(event.currentTarget instanceof HTMLElement)) return;
  const handle = event.currentTarget;
  const scroller = handle.closest<HTMLElement>("[data-deck-scroller]");
  if (!scroller) return;
  if (!deck.columns.some((column) => column.id === columnId)) return;

  event.preventDefault();
  try {
    handle.setPointerCapture(event.pointerId);
  } catch {
    // pointer capture is best-effort
  }
  session = {
    columnId,
    pointerId: event.pointerId,
    startX: event.clientX,
    startY: event.clientY,
    clientX: event.clientX,
    clientY: event.clientY,
    active: false,
    scroller,
    originElement: findColumnElement(scroller, columnId),
    handle,
    frame: null,
  };
  window.addEventListener("pointermove", onPointerMove);
  window.addEventListener("pointerup", onPointerUp);
  window.addEventListener("pointercancel", onPointerCancel);
  window.addEventListener("keydown", onKeyDown);
}

export interface SidebarColumnDragState {
  columnId: string | null;
  dropIndex: number | null;
  dropY: number | null;
}

export const sidebarColumnDrag = $state<SidebarColumnDragState>({
  columnId: null,
  dropIndex: null,
  dropY: null,
});

const SIDEBAR_EDGE_SCROLL_ZONE_PX = 40;
const SIDEBAR_EDGE_SCROLL_SPEED_PX = 10;

interface SidebarDragSession {
  columnId: string;
  pointerId: number;
  startY: number;
  clientY: number;
  active: boolean;
  list: HTMLElement;
  scroller: HTMLElement;
  originElement: HTMLElement | null;
  handle: HTMLElement;
  frame: number | null;
}

let sidebarSession: SidebarDragSession | null = null;

function findSidebarRow(
  list: HTMLElement,
  columnId: string,
): HTMLElement | null {
  for (const node of list.querySelectorAll<HTMLElement>(
    "[data-sidebar-column-id]",
  )) {
    if (node.dataset.sidebarColumnId === columnId) return node;
  }
  return null;
}

function updateSidebarDropPosition(current: SidebarDragSession): void {
  const listRect = current.list.getBoundingClientRect();
  const rows = [
    ...current.list.querySelectorAll<HTMLElement>("[data-sidebar-column-id]"),
  ]
    .map((node) => ({
      id: node.dataset.sidebarColumnId ?? "",
      rect: node.getBoundingClientRect(),
    }))
    .filter((item) => item.id !== "" && item.rect.height > 0)
    .sort((a, b) => a.rect.top - b.rect.top);
  const others = rows.filter((item) => item.id !== current.columnId);
  if (others.length === 0) {
    sidebarColumnDrag.dropIndex = null;
    sidebarColumnDrag.dropY = null;
    return;
  }
  const centers = others.map((item) => item.rect.top + item.rect.height / 2);
  const index = insertionIndex(centers, current.clientY);
  const edge =
    index < others.length
      ? others[index]!.rect.top
      : others[others.length - 1]!.rect.bottom;
  sidebarColumnDrag.dropIndex = index;
  sidebarColumnDrag.dropY = edge - listRect.top;
}

function sidebarAutoScrollTick(): void {
  const current = sidebarSession;
  if (!current?.active) return;
  const rect = current.scroller.getBoundingClientRect();
  let delta = 0;
  if (current.clientY < rect.top + SIDEBAR_EDGE_SCROLL_ZONE_PX) {
    delta = -SIDEBAR_EDGE_SCROLL_SPEED_PX;
  } else if (current.clientY > rect.bottom - SIDEBAR_EDGE_SCROLL_ZONE_PX) {
    delta = SIDEBAR_EDGE_SCROLL_SPEED_PX;
  }
  if (delta !== 0) {
    const max = Math.max(
      0,
      current.scroller.scrollHeight - current.scroller.clientHeight,
    );
    const next = Math.max(
      0,
      Math.min(max, current.scroller.scrollTop + delta),
    );
    if (next !== current.scroller.scrollTop) {
      current.scroller.scrollTop = next;
      updateSidebarDropPosition(current);
    }
  }
  current.frame = requestAnimationFrame(sidebarAutoScrollTick);
}

function activateSidebarDrag(current: SidebarDragSession): void {
  current.active = true;
  sidebarColumnDrag.columnId = current.columnId;
  document.body.classList.add("deck-dragging");
  current.originElement?.classList.add("deck-column-dragging");
  updateSidebarDropPosition(current);
  current.frame = requestAnimationFrame(sidebarAutoScrollTick);
}

function onSidebarPointerMove(event: PointerEvent): void {
  const current = sidebarSession;
  if (!current || event.pointerId !== current.pointerId) return;
  current.clientY = event.clientY;
  if (!current.active) {
    if (Math.abs(event.clientY - current.startY) < DRAG_THRESHOLD_PX) return;
    activateSidebarDrag(current);
  }
  updateSidebarDropPosition(current);
}

function cleanupSidebarDrag(current: SidebarDragSession): void {
  window.removeEventListener("pointermove", onSidebarPointerMove);
  window.removeEventListener("pointerup", onSidebarPointerUp);
  window.removeEventListener("pointercancel", onSidebarPointerCancel);
  window.removeEventListener("keydown", onSidebarKeyDown);
  if (current.frame !== null) {
    cancelAnimationFrame(current.frame);
    current.frame = null;
  }
  try {
    if (current.handle.hasPointerCapture(current.pointerId)) {
      current.handle.releasePointerCapture(current.pointerId);
    }
  } catch {
    // capture may already be released
  }
  document.body.classList.remove("deck-dragging");
  current.originElement?.classList.remove("deck-column-dragging");
  sidebarSession = null;
}

function finishSidebarDrag(commit: boolean): void {
  const current = sidebarSession;
  if (!current) return;
  const dropIndex = sidebarColumnDrag.dropIndex;
  const wasActive = current.active;
  cleanupSidebarDrag(current);
  if (commit && wasActive && dropIndex !== null) {
    moveColumnTo(current.columnId, dropIndex);
  }
  sidebarColumnDrag.columnId = null;
  sidebarColumnDrag.dropIndex = null;
  sidebarColumnDrag.dropY = null;
}

function onSidebarPointerUp(event: PointerEvent): void {
  if (sidebarSession && event.pointerId === sidebarSession.pointerId) {
    finishSidebarDrag(true);
  }
}

function onSidebarPointerCancel(event: PointerEvent): void {
  if (sidebarSession && event.pointerId === sidebarSession.pointerId) {
    finishSidebarDrag(false);
  }
}

function onSidebarKeyDown(event: KeyboardEvent): void {
  if (event.key !== "Escape") return;
  event.preventDefault();
  finishSidebarDrag(false);
}

/** Begin a vertical column reorder drag from a sidebar column handle. */
export function startSidebarColumnDrag(
  event: PointerEvent,
  columnId: string,
): void {
  if (event.pointerType === "mouse" && event.button !== 0) return;
  if (deck.columns.length < 2) return;
  if (!(event.currentTarget instanceof HTMLElement)) return;
  const handle = event.currentTarget;
  const list = handle.closest<HTMLElement>("[data-deck-list]");
  const scroller = handle.closest<HTMLElement>("[data-sidebar-nav]");
  if (!list || !scroller) return;
  if (!deck.columns.some((column) => column.id === columnId)) return;

  event.preventDefault();
  try {
    handle.setPointerCapture(event.pointerId);
  } catch {
    // pointer capture is best-effort
  }
  sidebarSession = {
    columnId,
    pointerId: event.pointerId,
    startY: event.clientY,
    clientY: event.clientY,
    active: false,
    list,
    scroller,
    originElement: findSidebarRow(list, columnId),
    handle,
    frame: null,
  };
  window.addEventListener("pointermove", onSidebarPointerMove);
  window.addEventListener("pointerup", onSidebarPointerUp);
  window.addEventListener("pointercancel", onSidebarPointerCancel);
  window.addEventListener("keydown", onSidebarKeyDown);
}
