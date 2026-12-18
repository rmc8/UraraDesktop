import { chatState, loadConvoRequests } from "$lib/state/chat.svelte";

export type MessagesListTab = "chats" | "requests";

/** Which conversation list the messages views show. Shared so notifications can open requests. */
export const messagesUi = $state<{ listTab: MessagesListTab }>({
  listTab: "chats",
});

export function selectMessagesTab(tab: MessagesListTab): void {
  messagesUi.listTab = tab;
  if (tab === "requests" && chatState.requestsStatus === "idle") {
    void loadConvoRequests();
  }
}

export function resetMessagesUi(): void {
  messagesUi.listTab = "chats";
}
