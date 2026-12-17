const STORAGE_KEY = "urara-desktop.scroll";
const PERSIST_DELAY_MS = 300;
const RESTORE_TIMEOUT_MS = 5000;

export type ScrollAxis = "x" | "y";

export interface ScrollMemoryOptions {
  key: string;
  axis?: ScrollAxis;
}

let positions: Record<string, number> | null = null;
let persistTimer: ReturnType<typeof setTimeout> | null = null;

/** Parse persisted scroll offsets, dropping malformed entries. */
export function parseScrollPositions(
  raw: string | null,
): Record<string, number> {
  if (!raw) return {};
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
      return {};
    }
    const result: Record<string, number> = {};
    for (const [key, value] of Object.entries(parsed)) {
      if (
        key.length > 0 &&
        typeof value === "number" &&
        Number.isFinite(value) &&
        value > 0
      ) {
        result[key] = Math.round(value);
      }
    }
    return result;
  } catch {
    return {};
  }
}

/** Namespace a scroll key by account so accounts do not share positions. */
export function accountScrollKey(
  accountDid: string | null | undefined,
  key: string,
): string {
  return `${accountDid || "local"}:${key}`;
}

function getPositions(): Record<string, number> {
  if (!positions) {
    if (typeof localStorage === "undefined") return {};
    positions = parseScrollPositions(localStorage.getItem(STORAGE_KEY));
  }
  return positions;
}

function persist(): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(getPositions()));
  } catch {
    // storage may be unavailable in private contexts
  }
}

function schedulePersist(): void {
  if (typeof setTimeout === "undefined") return;
  if (persistTimer !== null) clearTimeout(persistTimer);
  persistTimer = setTimeout(() => {
    persistTimer = null;
    persist();
  }, PERSIST_DELAY_MS);
}

function normalize(
  param: ScrollMemoryOptions | string,
): Required<ScrollMemoryOptions> {
  if (typeof param === "string") return { key: param, axis: "y" };
  return { key: param.key, axis: param.axis ?? "y" };
}

/**
 * Svelte action that remembers a scroll container's offset across mounts,
 * layout switches, and app restarts. Restoration waits for async content
 * to grow the scrollable area before giving up.
 */
export function scrollMemory(
  node: HTMLElement,
  param: ScrollMemoryOptions | string,
) {
  let options = normalize(param);

  const read = () =>
    options.axis === "x" ? node.scrollLeft : node.scrollTop;
  const write = (value: number) => {
    if (options.axis === "x") node.scrollLeft = value;
    else node.scrollTop = value;
  };
  const maxScroll = () => {
    const max =
      options.axis === "x"
        ? node.scrollWidth - node.clientWidth
        : node.scrollHeight - node.clientHeight;
    return Math.max(0, max);
  };

  let restoring = false;
  let restoreTarget = 0;
  let restoreFrame: number | null = null;
  let restoreTimer: ReturnType<typeof setTimeout> | null = null;
  let mutationObserver: MutationObserver | null = null;

  function cancelRestore(): void {
    restoring = false;
    if (restoreFrame !== null) {
      cancelAnimationFrame(restoreFrame);
      restoreFrame = null;
    }
    if (restoreTimer !== null) {
      clearTimeout(restoreTimer);
      restoreTimer = null;
    }
    mutationObserver?.disconnect();
    mutationObserver = null;
    node.removeEventListener("wheel", cancelRestore);
    node.removeEventListener("touchstart", cancelRestore);
    node.removeEventListener("pointerdown", cancelRestore);
    node.removeEventListener("keydown", cancelRestore);
  }

  function tryRestore(): void {
    if (!restoring) return;
    const max = maxScroll();
    if (max <= 0) return;
    const value = Math.min(restoreTarget, max);
    if (Math.abs(read() - value) > 1) write(value);
    if (max >= restoreTarget && Math.abs(read() - restoreTarget) <= 1) {
      cancelRestore();
    }
  }

  function restore(): void {
    cancelRestore();
    const target = getPositions()[options.key] ?? 0;
    if (target <= 0) return;
    restoring = true;
    restoreTarget = target;
    node.addEventListener("wheel", cancelRestore, { passive: true });
    node.addEventListener("touchstart", cancelRestore, { passive: true });
    node.addEventListener("pointerdown", cancelRestore, { passive: true });
    node.addEventListener("keydown", cancelRestore);
    if (typeof MutationObserver !== "undefined") {
      mutationObserver = new MutationObserver(tryRestore);
      mutationObserver.observe(node, { childList: true, subtree: true });
    }
    restoreFrame = requestAnimationFrame(() => {
      restoreFrame = null;
      tryRestore();
    });
    restoreTimer = setTimeout(cancelRestore, RESTORE_TIMEOUT_MS);
  }

  function recordCurrent(): void {
    const store = getPositions();
    const value = Math.round(read());
    if (value > 0) store[options.key] = value;
    else delete store[options.key];
  }

  function onScroll(): void {
    if (restoring) return;
    recordCurrent();
    schedulePersist();
  }

  node.addEventListener("scroll", onScroll, { passive: true });
  restore();

  return {
    update(next: ScrollMemoryOptions | string) {
      const normalized = normalize(next);
      if (
        normalized.key === options.key &&
        normalized.axis === options.axis
      ) {
        return;
      }
      if (!restoring) recordCurrent();
      persist();
      cancelRestore();
      options = normalized;
      restore();
    },
    destroy() {
      if (!restoring) recordCurrent();
      persist();
      cancelRestore();
      node.removeEventListener("scroll", onScroll);
    },
  };
}
