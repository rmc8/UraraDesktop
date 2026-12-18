import { isQuickFilterId, type QuickFilterId } from "$lib/domain/quickFilter";

export const quickFilterState = $state<{
  active: QuickFilterId[];
}>({ active: [] });

export function toggleQuickFilter(id: QuickFilterId): void {
  quickFilterState.active = quickFilterState.active.includes(id)
    ? quickFilterState.active.filter((item) => item !== id)
    : [...quickFilterState.active, id];
}

export function clearQuickFilters(): void {
  quickFilterState.active = [];
}

export function restoreQuickFilters(raw: string | null): void {
  if (!raw) return;
  quickFilterState.active = raw
    .split(",")
    .map((value) => value.trim())
    .filter(isQuickFilterId);
}
