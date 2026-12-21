import {
  addListMember as requestAddListMember,
  createList,
  deleteList as requestDeleteList,
  getListMembers,
  listSavedLists,
  removeListMember as requestRemoveListMember,
  updateList as requestUpdateList,
} from "$lib/api/savedLists";
import { auth, isTauriRuntime } from "$lib/state/auth.svelte";
import { toAppError, type AppError } from "$lib/domain/errors";
import type {
  ListMemberPage,
  SavedListSummary,
} from "$lib/domain/savedModel";

export type { SavedListSummary } from "$lib/domain/savedModel";

export const savedLists = $state<{
  items: SavedListSummary[];
  loading: boolean;
  loaded: boolean;
  saving: boolean;
  error: AppError | null;
}>({
  items: [],
  loading: false,
  loaded: false,
  saving: false,
  error: null,
});

export async function loadSavedLists(force = false): Promise<void> {
  if (!isTauriRuntime() || auth.status !== "ready") return;
  if (savedLists.loading) return;
  if (savedLists.loaded && !force) return;

  const selection = auth.selection;
  savedLists.loading = true;
  savedLists.error = null;

  try {
    const items = await listSavedLists();
    if (auth.selection !== selection) return;
    savedLists.items = items;
    savedLists.loaded = true;
  } catch (error) {
    if (auth.selection === selection) {
      savedLists.error = toAppError(error, "lists");
    }
  } finally {
    savedLists.loading = false;
  }
}

async function runListMutation(
  action: () => Promise<void>,
): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready" || savedLists.saving) {
    return false;
  }
  const selection = auth.selection;
  savedLists.saving = true;
  savedLists.error = null;
  try {
    await action();
    if (auth.selection !== selection) return false;
    await loadSavedLists(true);
    return true;
  } catch (error) {
    if (auth.selection === selection) {
      savedLists.error = toAppError(error, "lists");
    }
    return false;
  } finally {
    savedLists.saving = false;
  }
}

export async function createSavedList(
  name: string,
  description: string,
): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready" || savedLists.saving) {
    return false;
  }
  const selection = auth.selection;
  const trimmedName = name.trim();
  const trimmedDescription = description.trim();
  savedLists.saving = true;
  savedLists.error = null;
  try {
    const uri = await createList(trimmedName, trimmedDescription);
    if (auth.selection !== selection) return false;
    const summary: SavedListSummary = {
      uri,
      name: trimmedName,
      description: trimmedDescription || null,
      ...(auth.account?.handle ? { creatorHandle: auth.account.handle } : {}),
    };
    savedLists.items = [
      summary,
      ...savedLists.items.filter((item) => item.uri !== uri),
    ];
    return true;
  } catch (error) {
    if (auth.selection === selection) {
      savedLists.error = toAppError(error, "lists");
    }
    return false;
  } finally {
    savedLists.saving = false;
  }
}

export function updateSavedList(
  uri: string,
  name: string,
  description: string,
): Promise<boolean> {
  return runListMutation(async () => {
    await requestUpdateList(uri, name.trim(), description.trim());
  });
}

export function deleteSavedList(uri: string): Promise<boolean> {
  return runListMutation(async () => {
    await requestDeleteList(uri);
  });
}

export function fetchListMembers(
  uri: string,
  cursor: string | null = null,
): Promise<ListMemberPage> {
  return getListMembers(uri, cursor);
}

export async function addListMember(
  uri: string,
  actor: string,
): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;
  savedLists.error = null;
  try {
    await requestAddListMember(uri, actor.trim());
    return auth.selection === selection;
  } catch (error) {
    if (auth.selection === selection) {
      savedLists.error = toAppError(error, "lists");
    }
    return false;
  }
}

export async function removeListMember(itemUri: string): Promise<boolean> {
  if (!isTauriRuntime() || auth.status !== "ready") return false;
  const selection = auth.selection;
  savedLists.error = null;
  try {
    await requestRemoveListMember(itemUri);
    return auth.selection === selection;
  } catch (error) {
    if (auth.selection === selection) {
      savedLists.error = toAppError(error, "lists");
    }
    return false;
  }
}

export function clearSavedLists(): void {
  savedLists.items = [];
  savedLists.loaded = false;
  savedLists.loading = false;
  savedLists.saving = false;
  savedLists.error = null;
}
