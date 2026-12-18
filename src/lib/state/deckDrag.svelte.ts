import { deck, moveColumnTo } from "$lib/state/deck.svelte";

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

export interface VerticalColumnDragState {
  columnId: string | null;
  dropIndex: number | null;
  dropY: number | null;
}

/** @deprecated Use `VerticalColumnDragState`. */
export type SidebarColumnDragState = VerticalColumnDragState;

export const sidebarColumnDrag = $state<VerticalColumnDragState>({
  columnId: null,
  dropIndex: null,
  dropY: null,
});

export const manageColumnDrag = $state<VerticalColumnDragState>({
  columnId: null,
  dropIndex: null,
  dropY: null,
});

interface VerticalDragConfig {
  state: VerticalColumnDragState;
  listSelector: string;
  scrollerSelector: string;
  rowSelector: string;
  rowAttr: string;
  edgeZonePx: number;
  edgeSpeedPx: number;
}

interface VerticalDragSession {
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

/** Build a pointer-driven vertical column reorder for one list surface. */
function createVerticalColumnDrag(
  config: VerticalDragConfig,
): (event: PointerEvent, columnId: string) => void {
  const { state } = config;
  let session: VerticalDragSession | null = null;

  function findRow(list: HTMLElement, columnId: string): HTMLElement | null {
    for (const node of list.querySelectorAll<HTMLElement>(config.rowSelector)) {
      if (node.getAttribute(config.rowAttr) === columnId) return node;
    }
    return null;
  }

  function updateDropPosition(current: VerticalDragSession): void {
    const listRect = current.list.getBoundingClientRect();
    const rows = [
      ...current.list.querySelectorAll<HTMLElement>(config.rowSelector),
    ]
      .map((node) => ({
        id: node.getAttribute(config.rowAttr) ?? "",
        rect: node.getBoundingClientRect(),
      }))
      .filter((item) => item.id !== "" && item.rect.height > 0)
      .sort((a, b) => a.rect.top - b.rect.top);
    const others = rows.filter((item) => item.id !== current.columnId);
    if (others.length === 0) {
      state.dropIndex = null;
      state.dropY = null;
      return;
    }
    const centers = others.map((item) => item.rect.top + item.rect.height / 2);
    const index = insertionIndex(centers, current.clientY);
    const edge =
      index < others.length
        ? others[index]!.rect.top
        : others[others.length - 1]!.rect.bottom;
    state.dropIndex = index;
    state.dropY = edge - listRect.top;
  }

  function autoScrollTick(): void {
    const current = session;
    if (!current?.active) return;
    const rect = current.scroller.getBoundingClientRect();
    let delta = 0;
    if (current.clientY < rect.top + config.edgeZonePx) {
      delta = -config.edgeSpeedPx;
    } else if (current.clientY > rect.bottom - config.edgeZonePx) {
      delta = config.edgeSpeedPx;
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
        updateDropPosition(current);
      }
    }
    current.frame = requestAnimationFrame(autoScrollTick);
  }

  function activate(current: VerticalDragSession): void {
    current.active = true;
    state.columnId = current.columnId;
    document.body.classList.add("deck-dragging");
    current.originElement?.classList.add("deck-column-dragging");
    updateDropPosition(current);
    current.frame = requestAnimationFrame(autoScrollTick);
  }

  function onPointerMove(event: PointerEvent): void {
    const current = session;
    if (!current || event.pointerId !== current.pointerId) return;
    current.clientY = event.clientY;
    if (!current.active) {
      if (Math.abs(event.clientY - current.startY) < DRAG_THRESHOLD_PX) return;
      activate(current);
    }
    updateDropPosition(current);
  }

  function cleanup(current: VerticalDragSession): void {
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
    const dropIndex = state.dropIndex;
    const wasActive = current.active;
    cleanup(current);
    if (commit && wasActive && dropIndex !== null) {
      moveColumnTo(current.columnId, dropIndex);
    }
    state.columnId = null;
    state.dropIndex = null;
    state.dropY = null;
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

  return function start(event: PointerEvent, columnId: string): void {
    if (event.pointerType === "mouse" && event.button !== 0) return;
    if (deck.columns.length < 2) return;
    if (!(event.currentTarget instanceof HTMLElement)) return;
    const handle = event.currentTarget;
    const list = handle.closest<HTMLElement>(config.listSelector);
    const scroller = handle.closest<HTMLElement>(config.scrollerSelector);
    if (!list || !scroller) return;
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
      startY: event.clientY,
      clientY: event.clientY,
      active: false,
      list,
      scroller,
      originElement: findRow(list, columnId),
      handle,
      frame: null,
    };
    window.addEventListener("pointermove", onPointerMove);
    window.addEventListener("pointerup", onPointerUp);
    window.addEventListener("pointercancel", onPointerCancel);
    window.addEventListener("keydown", onKeyDown);
  };
}

/** Begin a vertical column reorder drag from a sidebar column handle. */
export const startSidebarColumnDrag = createVerticalColumnDrag({
  state: sidebarColumnDrag,
  listSelector: "[data-deck-list]",
  scrollerSelector: "[data-sidebar-nav]",
  rowSelector: "[data-sidebar-column-id]",
  rowAttr: "data-sidebar-column-id",
  edgeZonePx: 40,
  edgeSpeedPx: 10,
});

/** Begin a vertical column reorder drag from a deck-manage row handle. */
export const startManageColumnDrag = createVerticalColumnDrag({
  state: manageColumnDrag,
  listSelector: "[data-manage-column-list]",
  scrollerSelector: "[data-manage-columns]",
  rowSelector: "[data-manage-column-id]",
  rowAttr: "data-manage-column-id",
  edgeZonePx: 40,
  edgeSpeedPx: 10,
});
