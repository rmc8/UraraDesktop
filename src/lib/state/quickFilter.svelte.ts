import { isQuickFilterId, type QuickFilterId } from "$lib/domain/quickFilter";

export const quickFilterState = $state<{
  active: QuickFilterId[];
  activeLocalFeedId: string | null;
}>({ active: [], activeLocalFeedId: null });

export function toggleQuickFilter(id: QuickFilterId): void {
  quickFilterState.activeLocalFeedId = null;
  quickFilterState.active = quickFilterState.active.includes(id)
    ? quickFilterState.active.filter((item) => item !== id)
    : [...quickFilterState.active, id];
}

export function clearQuickFilters(): void {
  quickFilterState.active = [];
  quickFilterState.activeLocalFeedId = null;
}

export function applyQuickFilterPreset(
  id: string,
  filters: readonly QuickFilterId[],
): void {
  quickFilterState.active = [...filters];
  quickFilterState.activeLocalFeedId = id;
}

export function restoreQuickFilters(raw: string | null): void {
  if (!raw) return;
  quickFilterState.active = raw
    .split(",")
    .map((value) => value.trim())
    .filter(isQuickFilterId);
}
