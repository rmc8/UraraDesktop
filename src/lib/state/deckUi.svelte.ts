/** One-shot request for DeckView to reveal a column after it is added. */
export const deckUi = $state<{
  focusColumnId: string | null;
  activeColumnId: string | null;
}>({
  focusColumnId: null,
  activeColumnId: null,
});

export function focusColumn(columnId: string): void {
  deckUi.focusColumnId = columnId;
  deckUi.activeColumnId = columnId;
}

export function setActiveColumn(columnId: string | null): void {
  deckUi.activeColumnId = columnId;
}

export const deckSettingsUi = $state<{ columnId: string | null }>({
  columnId: null,
});

export const deckManageUi = $state<{ open: boolean }>({ open: false });

export const deckAddUi = $state<{ open: boolean }>({ open: false });

export function openDeckManage(): void {
  deckManageUi.open = true;
}

export function closeDeckManage(): void {
  deckManageUi.open = false;
}

export function openDeckAddDialog(): void {
  deckAddUi.open = true;
}

export function closeDeckAddDialog(): void {
  deckAddUi.open = false;
}

export function openColumnSettings(columnId: string): void {
  deckSettingsUi.columnId = columnId;
}

export function closeColumnSettings(): void {
  deckSettingsUi.columnId = null;
}
