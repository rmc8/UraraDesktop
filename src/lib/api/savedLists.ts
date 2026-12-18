import { invoke } from "@tauri-apps/api/core";
import type {
  ListMemberPage,
  SavedListSummary,
} from "$lib/domain/savedModel";

export function listSavedLists(): Promise<SavedListSummary[]> {
  return invoke<SavedListSummary[]>("list_saved_lists");
}

export function createList(
  name: string,
  description: string,
  purpose?: "modlist" | "curatelist",
): Promise<string> {
  if (purpose) {
    return invoke<string>("create_list", { name, description, purpose });
  }
  return invoke<string>("create_list", { name, description });
}

export function updateList(
  uri: string,
  name: string,
  description: string,
): Promise<void> {
  return invoke("update_list", { uri, name, description });
}

export function deleteList(uri: string): Promise<void> {
  return invoke("delete_list", { uri });
}

export function getListMembers(
  uri: string,
  cursor: string | null,
): Promise<ListMemberPage> {
  return invoke<ListMemberPage>("get_list_members", { uri, cursor });
}

export function addListMember(uri: string, actor: string): Promise<string> {
  return invoke<string>("add_list_member", { uri, actor });
}

export function removeListMember(item: string): Promise<void> {
  return invoke("remove_list_member", { item });
}
