export interface ColumnStateHooks {
  create?: (columnId: string) => void;
  remove?: (columnId: string) => void;
}

const registry = new Map<string, ColumnStateHooks>();

/**
 * Register lifecycle hooks for a column kind. Feature state modules register
 * themselves so the deck model does not import every feature's state.
 */
export function registerColumnState(
  kind: string,
  hooks: ColumnStateHooks,
): void {
  registry.set(kind, hooks);
}

export function createColumnState(kind: string, columnId: string): void {
  registry.get(kind)?.create?.(columnId);
}

export function removeColumnState(kind: string, columnId: string): void {
  registry.get(kind)?.remove?.(columnId);
}
