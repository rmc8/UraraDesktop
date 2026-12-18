export const supportUi = $state<{ open: boolean }>({ open: false });

export function openSupportDialog(): void {
  supportUi.open = true;
}

export function closeSupportDialog(): void {
  supportUi.open = false;
}
