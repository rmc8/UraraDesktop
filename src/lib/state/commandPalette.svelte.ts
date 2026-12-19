export const commandPaletteUi = $state<{ open: boolean; query: string }>({
  open: false,
  query: "",
});

export function openCommandPalette(): void {
  commandPaletteUi.query = "";
  commandPaletteUi.open = true;
}

export function closeCommandPalette(): void {
  commandPaletteUi.open = false;
}
