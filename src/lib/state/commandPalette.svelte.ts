export const commandPaletteUi = $state<{ open: boolean }>({ open: false });

export function openCommandPalette(): void {
  commandPaletteUi.open = true;
}

export function closeCommandPalette(): void {
  commandPaletteUi.open = false;
}
