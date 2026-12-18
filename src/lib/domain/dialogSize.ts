/**
 * Shared frame and size scale for deck / settings windows. Each size has a
 * fixed height so the centered dialog does not jump when its content changes.
 */
export type DialogSize = "small" | "medium" | "large";

const DIALOG_BASE = "flex flex-col overflow-hidden";

const DIALOG_SIZES: Record<DialogSize, string> = {
  small:
    "h-[55vh] w-[min(92vw,27rem)] max-w-[min(92vw,27rem)] sm:max-w-[min(92vw,27rem)]",
  medium:
    "h-[72vh] w-[min(88vw,52rem)] max-w-[min(88vw,52rem)] sm:max-w-[min(88vw,52rem)]",
  large:
    "h-[80vh] w-[min(92vw,64rem)] max-w-[min(92vw,64rem)] sm:max-w-[min(92vw,64rem)]",
};

export function settingsDialogClass(size: DialogSize): string {
  return `${DIALOG_BASE} ${DIALOG_SIZES[size]}`;
}
