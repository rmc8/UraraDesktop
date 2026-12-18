/** Post highlighted by keyboard navigation (the J/K shortcut). */
export const postFocus = $state<{ id: string | null }>({ id: null });

export function setPostFocus(id: string | null): void {
  postFocus.id = id;
}
