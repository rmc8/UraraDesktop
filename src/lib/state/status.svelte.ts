import { getBskyStatus, type BskyIncident } from "$lib/api/status";
import { isTauriRuntime } from "$lib/state/auth.svelte";

export const bskyStatusState = $state<{
  loading: boolean;
  incident: BskyIncident | null;
  dismissedId: string | null;
}>({
  loading: false,
  incident: null,
  dismissedId: null,
});

let inFlight = false;
let lastChecked = 0;

export async function checkBskyStatus(force = false): Promise<void> {
  if (!isTauriRuntime() || inFlight) return;
  const now = Date.now();
  if (!force && now - lastChecked < 60_000) return;
  lastChecked = now;
  inFlight = true;
  bskyStatusState.loading = true;
  try {
    const response = await getBskyStatus();
    bskyStatusState.incident = response.ok
      ? (response.incident ?? null)
      : bskyStatusState.incident;
  } catch {
    // Status checks are best-effort and stay quiet on failure.
  } finally {
    bskyStatusState.loading = false;
    inFlight = false;
  }
}

export function dismissBskyStatus(): void {
  bskyStatusState.dismissedId = bskyStatusState.incident?.id ?? null;
}

/** Start periodic status checks; returns a teardown function. */
export function startBskyStatusPolling(): () => void {
  if (typeof window === "undefined") return () => {};
  void checkBskyStatus(true);
  const timer = window.setInterval(() => {
    if (!document.hidden) void checkBskyStatus(true);
  }, 120_000);
  return () => window.clearInterval(timer);
}
