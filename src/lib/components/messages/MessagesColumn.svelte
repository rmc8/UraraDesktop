<script lang="ts">
  import { untrack } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import Bell from "@lucide/svelte/icons/bell";
  import BellOff from "@lucide/svelte/icons/bell-off";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import LogOut from "@lucide/svelte/icons/log-out";
  import LinkIcon from "@lucide/svelte/icons/link";
  import MoreHorizontal from "@lucide/svelte/icons/more-horizontal";
  import Reply from "@lucide/svelte/icons/reply";
  import Send from "@lucide/svelte/icons/send";
  import Settings2 from "@lucide/svelte/icons/settings-2";
  import Users from "@lucide/svelte/icons/users";
  import X from "@lucide/svelte/icons/x";
  import ChatMessageItem from "./ChatMessageItem.svelte";
  import GroupSettingsDialog from "./GroupSettingsDialog.svelte";
  import JoinGroupDialog from "./JoinGroupDialog.svelte";
  import NewGroupDialog from "./NewGroupDialog.svelte";
  import DeckColumnHeader from "../deck/DeckColumnHeader.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
  import { Input } from "$lib/components/ui/input";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import {
    acceptConvoRequest,
    chatState,
    chatUnread,
    clearActiveConvo,
    deleteMessageForSelf,
    loadConvoRequests,
    loadConvos,
    loadMessages,
    loadMoreConvoRequests,
    loadMoreConvos,
    loadMoreMessages,
    leaveChatConvo,
    sendChatMessage,
    setConvoMuted,
    toggleMessageReaction,
  } from "$lib/state/chat.svelte";
  import {
    isGroupConvo,
    type ChatMember,
    type ChatMessage,
    type ConvoSummary,
  } from "$lib/domain/chatModel";
  import { columnWidth, type DeckUtilityColumn } from "$lib/domain/deckModel";
  import { errorText } from "$lib/state/errorText";
  import { t } from "$lib/state/i18n.svelte";
  import { messagesUi, selectMessagesTab } from "$lib/state/messagesUi.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/domain/scrollMemory";
  import { formatRelativeTime } from "$lib/domain/time";
  import { cn } from "$lib/domain/utils";

  let {
    column,
    index,
    preview = false,
  }: { column: DeckUtilityColumn; index: number; preview?: boolean } = $props();

  const width = $derived(columnWidth(column));
  const scrollKey = $derived(
    accountScrollKey(auth.account?.did, `column:${column.id}`),
  );
  let draft = $state("");
  let messageScroll = $state<HTMLDivElement | null>(null);
  let newGroupOpen = $state(false);
  let joinGroupOpen = $state(false);
  let groupSettingsOpen = $state(false);
  let replyTarget = $state<ChatMessage | null>(null);
  let seenActiveConvo = "";
  const listTab = $derived(messagesUi.listTab);
  let acceptingId = $state<string | null>(null);

  const selectedConvo = $derived(
    chatState.convos.find((convo) => convo.id === chatState.activeConvoId) ??
      null,
  );
  const activeIsGroup = $derived(
    selectedConvo ? isGroupConvo(selectedConvo) : false,
  );
  const activeMember = $derived(
    selectedConvo ? otherMember(selectedConvo) : null,
  );
  const lastMessageId = $derived(chatState.messages.at(-1)?.id ?? null);
  const showThread = $derived(Boolean(chatState.activeConvoId));
  const listConvos = $derived(
    listTab === "requests" ? chatState.requestConvos : chatState.convos,
  );
  const listStatus = $derived(
    listTab === "requests" ? chatState.requestsStatus : chatState.status,
  );
  const listError = $derived(
    listTab === "requests" ? chatState.requestsError : chatState.error,
  );
  const listCursor = $derived(
    listTab === "requests" ? chatState.requestsCursor : chatState.cursor,
  );
  const listLoadingMore = $derived(
    listTab === "requests"
      ? chatState.requestsLoadingMore
      : chatState.loadingMore,
  );

  $effect(() => {
    const ready = auth.status === "ready" && Boolean(auth.account);
    // Track status so the reset on account switch triggers a reload.
    const status = chatState.status;
    void auth.selection;
    if (preview || !ready || !isTauriRuntime()) return;
    if (status !== "idle") return;
    untrack(() => void loadConvos());
  });

  $effect(() => {
    const target = messageScroll;
    const lastId = lastMessageId;
    if (!target || !lastId) return;
    target.scrollTop = target.scrollHeight;
  });

  function otherMember(convo: ConvoSummary): ChatMember | null {
    const self = auth.account?.did;
    return (
      convo.members.find((member) => member.did !== self) ??
      convo.members[0] ??
      null
    );
  }

  function memberName(member: ChatMember | null): string {
    if (!member) return t("nav.messages");
    return member.displayName?.trim() || member.handle;
  }

  function memberInitial(member: ChatMember | null): string {
    const name = memberName(member);
    return [...name][0]?.toUpperCase() || "U";
  }

  function convoTitle(convo: ConvoSummary): string {
    if (isGroupConvo(convo)) {
      return convo.name?.trim() || t("messages.groupChat");
    }
    return memberName(otherMember(convo));
  }

  function senderLabel(convo: ConvoSummary, message: ChatMessage): string {
    if (message.senderDid === auth.account?.did) {
      return auth.account?.displayName?.trim() || auth.account?.handle || "";
    }
    if (message.senderName?.trim()) return message.senderName.trim();
    const member = convo.members.find((item) => item.did === message.senderDid);
    return member ? memberName(member) : "";
  }

  function handleReaction(message: ChatMessage, value: string): void {
    if (!selectedConvo) return;
    void toggleMessageReaction(selectedConvo.id, message, value);
  }

  function retryList(): void {
    if (listTab === "requests") void loadConvoRequests(true);
    else void loadConvos(true);
  }

  function loadMoreList(): void {
    if (listTab === "requests") void loadMoreConvoRequests();
    else void loadMoreConvos();
  }

  async function acceptRequest(convoId: string): Promise<void> {
    acceptingId = convoId;
    await acceptConvoRequest(convoId);
    acceptingId = null;
  }

  function toggleMute(convo: ConvoSummary): void {
    void setConvoMuted(convo.id, !convo.muted);
  }

  function leaveConversation(convo: ConvoSummary): void {
    void leaveChatConvo(convo.id);
  }

  function refresh() {
    if (preview) return;
    if (chatState.activeConvoId) {
      void loadMessages(chatState.activeConvoId, true);
    } else {
      void loadConvos(true);
    }
  }

  function closeThread() {
    replyTarget = null;
    clearActiveConvo();
    void loadConvos();
  }

  $effect(() => {
    const convoId = chatState.activeConvoId ?? "";
    if (convoId === seenActiveConvo) return;
    seenActiveConvo = convoId;
    replyTarget = null;
  });

  function handleReply(message: ChatMessage): void {
    replyTarget = message;
  }

  function handleDelete(message: ChatMessage): void {
    if (!selectedConvo) return;
    void deleteMessageForSelf(selectedConvo.id, message.id);
    if (replyTarget?.id === message.id) replyTarget = null;
  }

  async function submitMessage(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!draft.trim() || chatState.sending) return;
    const ok = await sendChatMessage(draft, replyTarget?.id ?? null);
    if (ok) {
      draft = "";
      replyTarget = null;
    }
  }
</script>

{#snippet memberAvatar(member: ChatMember | null, sizeClass: string)}
  <Avatar class={sizeClass}>
    {#if member?.avatar}
      <AvatarImage src={member.avatar} alt={memberName(member)} />
    {/if}
    <AvatarFallback class="bg-brand-soft text-xs font-medium text-brand">
      {memberInitial(member)}
    </AvatarFallback>
  </Avatar>
{/snippet}

{#snippet convoAvatar(convo: ConvoSummary, sizeClass: string)}
  {#if isGroupConvo(convo)}
    <span
      class={cn(
        "grid shrink-0 place-items-center rounded-full bg-panel-2 text-ink-muted",
        sizeClass,
      )}
    >
      <Users />
    </span>
  {:else}
    {@render memberAvatar(otherMember(convo), sizeClass)}
  {/if}
{/snippet}

<div
  data-column-id={column.id}
  style={`width:${width}px;min-width:${width}px`}
  class="flex shrink-0 flex-col border-r border-line last:border-r-0"
>
  <DeckColumnHeader
    {column}
    {index}
    title={showThread && selectedConvo
      ? convoTitle(selectedConvo)
      : t("nav.messages")}
    count={!showThread && listStatus === "ready" ? listConvos.length : null}
    {preview}
    refresh={refresh}
    refreshing={showThread
      ? chatState.messagesStatus === "loading"
      : chatState.status === "loading"}
  />

  {#if preview ||
    !isTauriRuntime() ||
    (auth.status !== "ready" && !isAuthInProgress())}
    <TimelineState message={t("timeline.signedOut")} />
  {:else if auth.status !== "ready"}
    <TimelineState loading message={t("timeline.loading")} />
  {:else if !showThread}
    <div
      class="flex shrink-0 items-center gap-1 border-b border-line px-3 py-1.5"
      role="tablist"
      aria-label={t("messages.tabsLabel")}
    >
      <button
        type="button"
        role="tab"
        aria-selected={listTab === "chats"}
        onclick={() => selectMessagesTab("chats")}
        class={cn(
          "h-7 rounded-lg px-2 text-xs transition-colors",
          listTab === "chats"
            ? "bg-panel-2 font-medium text-ink"
            : "text-ink-muted hover:bg-panel-2 hover:text-ink",
        )}
      >
        {t("messages.tabChats")}
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={listTab === "requests"}
        onclick={() => selectMessagesTab("requests")}
        class={cn(
          "inline-flex h-7 items-center gap-1 rounded-lg px-2 text-xs transition-colors",
          listTab === "requests"
            ? "bg-panel-2 font-medium text-ink"
            : "text-ink-muted hover:bg-panel-2 hover:text-ink",
        )}
      >
        {t("messages.tabRequests")}
        {#if chatUnread.requests > 0}
          <span class="font-mono tabular-nums text-ink-faint">
            {chatUnread.requests > 99 ? "99+" : chatUnread.requests}
          </span>
        {/if}
      </button>
    </div>
    {#if listTab === "requests" && chatState.actionError}
      <p class="border-b border-line px-4 py-2 text-xs text-danger">
        {errorText("messages.actionError", chatState.actionError)}
      </p>
    {/if}
    <div class="flex shrink-0 flex-col gap-1.5 border-b border-line px-4 py-2">
      <Button
        variant="outline"
        size="sm"
        disabled={preview || !isTauriRuntime() || auth.status !== "ready"}
        onclick={() => (newGroupOpen = true)}
        class="h-8 w-full justify-center gap-1.5 rounded-lg border-line text-xs"
      >
        <Users data-icon="inline-start" />
        {t("messages.newGroup")}
      </Button>
      <Button
        variant="outline"
        size="sm"
        disabled={preview || !isTauriRuntime() || auth.status !== "ready"}
        onclick={() => (joinGroupOpen = true)}
        class="h-8 w-full justify-center gap-1.5 rounded-lg border-line text-xs"
      >
        <LinkIcon data-icon="inline-start" />
        {t("messages.joinWithLink")}
      </Button>
    </div>
    <div
      use:scrollMemory={scrollKey}
      class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto"
    >
      {#if listStatus === "idle" || listStatus === "loading"}
        <TimelineState loading message={t("messages.loading")} />
      {:else if listStatus === "error"}
        <TimelineState
          message={errorText("messages.listError", listError)}
          onRetry={retryList}
        />
      {:else if listConvos.length === 0}
        <TimelineState
          message={listTab === "requests"
            ? t("messages.requestsEmpty")
            : t("messages.empty")}
        />
      {:else}
        <div>
          {#each listConvos as convo (convo.id)}
            {#if listTab === "requests"}
              <div
                class="flex w-full items-center gap-2.5 border-b border-line px-4 py-3"
              >
                {@render convoAvatar(convo, "size-9")}
                <span class="min-w-0 flex-1">
                  <span class="block truncate text-sm font-medium">
                    {convoTitle(convo)}
                  </span>
                  <span class="block truncate text-xs text-ink-muted">
                    {convo.lastText ?? ""}
                  </span>
                </span>
                <Button
                  size="sm"
                  disabled={acceptingId === convo.id}
                  onclick={() => void acceptRequest(convo.id)}
                  class="h-8 shrink-0 rounded-lg px-2.5 text-xs font-medium"
                >
                  {t("messages.acceptRequest")}
                </Button>
              </div>
            {:else}
              <button
                type="button"
                onclick={() => void loadMessages(convo.id)}
                class={cn(
                  "flex w-full items-center gap-2.5 border-b border-line px-4 py-3 text-left transition-colors hover:bg-panel-2/60",
                  convo.id === chatState.activeConvoId && "bg-panel-2",
                )}
              >
                {@render convoAvatar(convo, "size-9")}
                <span class="min-w-0 flex-1">
                  <span class="flex items-baseline justify-between gap-2">
                    <span class="flex min-w-0 items-center gap-1.5">
                      <span class="truncate text-sm font-medium">
                        {convoTitle(convo)}
                      </span>
                      {#if convo.muted}
                        <BellOff
                          class="size-3.5 shrink-0 text-ink-faint"
                          aria-label={t("messages.mutedConvo")}
                        />
                      {/if}
                    </span>
                    {#if convo.lastSentAt}
                      <span class="shrink-0 text-xs tabular-nums text-ink-faint">
                        {formatRelativeTime(convo.lastSentAt)}
                      </span>
                    {/if}
                  </span>
                  <span class="flex items-center justify-between gap-2">
                    <span class="truncate text-xs text-ink-muted">
                      {convo.lastText ?? ""}
                    </span>
                    {#if convo.unreadCount > 0}
                      <span class="shrink-0 font-mono text-xs tabular-nums text-ink-muted">
                        {convo.unreadCount > 99 ? "99+" : convo.unreadCount}
                      </span>
                    {/if}
                  </span>
                </span>
              </button>
            {/if}
          {/each}
          {#if listCursor}
            <div class="flex justify-center px-4 py-3">
              <Button
                variant="ghost"
                size="sm"
                disabled={listLoadingMore}
                onclick={loadMoreList}
                class="h-7 rounded-lg px-2 text-xs text-ink-faint hover:text-ink"
              >
                {#if listLoadingMore}
                  <LoaderCircle class="animate-spin" />
                {/if}
                {t("messages.loadMore")}
              </Button>
            </div>
          {/if}
        </div>
      {/if}
    </div>
  {:else}
    <div
      class="flex h-11 shrink-0 items-center gap-2 border-b border-line bg-canvas px-4"
    >
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("profile.back")}
        title={t("profile.back")}
        onclick={closeThread}
        class="size-7 rounded-lg text-ink-muted hover:bg-panel-2 hover:text-ink"
      >
        <ArrowLeft />
      </Button>
      {#if selectedConvo}
        {@render convoAvatar(selectedConvo, "size-7")}
      {/if}
      <span class="min-w-0 flex-1 leading-tight">
        <span class="block truncate text-sm font-medium">
          {selectedConvo ? convoTitle(selectedConvo) : ""}
        </span>
        {#if activeIsGroup && selectedConvo}
          <span class="block truncate text-xs text-ink-faint">
            {t("messages.memberCount", {
              count: selectedConvo.memberCount ?? selectedConvo.members.length,
            })}
          </span>
        {:else if activeMember}
          <span class="block truncate text-xs text-ink-faint">
            @{activeMember.handle}
          </span>
        {/if}
      </span>
      {#if activeIsGroup}
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("messages.groupSettings")}
          title={t("messages.groupSettings")}
          onclick={() => (groupSettingsOpen = true)}
          class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          <Settings2 />
        </Button>
      {/if}
      {#if selectedConvo}
        <DropdownMenu.Root>
          <DropdownMenu.Trigger>
            {#snippet child({ props })}
              <Button
                {...props}
                variant="ghost"
                size="icon-sm"
                aria-label={t("messages.convoMenu")}
                title={t("messages.convoMenu")}
                class="size-7 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
              >
                <MoreHorizontal />
              </Button>
            {/snippet}
          </DropdownMenu.Trigger>
          <DropdownMenu.Content align="end" class="w-52">
            <DropdownMenu.Item onSelect={() => toggleMute(selectedConvo)}>
              {#if selectedConvo.muted}
                <Bell data-icon="inline-start" />
              {:else}
                <BellOff data-icon="inline-start" />
              {/if}
              {selectedConvo.muted
                ? t("messages.unmuteConvo")
                : t("messages.muteConvo")}
            </DropdownMenu.Item>
            <DropdownMenu.Separator />
            <DropdownMenu.Item
              onSelect={() => leaveConversation(selectedConvo)}
            >
              <LogOut data-icon="inline-start" />
              {activeIsGroup
                ? t("messages.leaveGroup")
                : t("messages.leaveConvo")}
            </DropdownMenu.Item>
          </DropdownMenu.Content>
        </DropdownMenu.Root>
      {/if}
    </div>

    {#if chatState.messagesStatus === "idle" ||
      chatState.messagesStatus === "loading"}
      <TimelineState loading message={t("messages.loadingMessages")} />
    {:else if chatState.messagesStatus === "error"}
      <TimelineState
        message={errorText("messages.error", chatState.messagesError)}
        onRetry={() => {
          if (chatState.activeConvoId) {
            void loadMessages(chatState.activeConvoId, true);
          }
        }}
      />
    {:else}
      <div bind:this={messageScroll} class="min-h-0 flex-1 overflow-y-auto">
        <div class="flex w-full flex-col gap-2 px-4 py-3">
          {#if chatState.messagesCursor}
            <Button
              variant="ghost"
              size="sm"
              disabled={chatState.loadingMessagesMore}
              onclick={() => void loadMoreMessages()}
              class="h-7 self-center rounded-lg px-2 text-xs text-ink-faint hover:text-ink"
            >
              {#if chatState.loadingMessagesMore}
                <LoaderCircle class="animate-spin" />
              {/if}
              {t("messages.loadOlder")}
            </Button>
          {/if}

          {#if chatState.messages.length === 0}
            <p class="py-6 text-center text-sm text-ink-faint">
              {t("messages.emptyMessages")}
            </p>
          {:else}
            {#each chatState.messages as message (message.id)}
              <ChatMessageItem
                {message}
                own={message.senderDid === auth.account?.did}
                showSender={activeIsGroup}
                senderLabel={selectedConvo
                  ? senderLabel(selectedConvo, message)
                  : ""}
                reacting={chatState.reacting}
                onToggleReaction={handleReaction}
                onReply={handleReply}
                onDelete={handleDelete}
              />
            {/each}
          {/if}

          {#if chatState.messagesLoadMoreError}
            <p class="text-center text-xs text-danger">
              {errorText("messages.error", chatState.messagesLoadMoreError)}
            </p>
          {/if}
        </div>
      </div>

      <form
        onsubmit={submitMessage}
        class="shrink-0 border-t border-line bg-canvas px-4 py-3"
      >
        {#if replyTarget}
          <div
            class="mb-2 flex items-center justify-between gap-2 rounded-lg border border-line bg-panel-2 px-2 py-1.5 text-xs text-ink-muted"
          >
            <span class="flex min-w-0 items-center gap-1.5">
              <Reply class="size-3.5 shrink-0" />
              <span class="truncate">
                {t("messages.replyingTo", {
                  name: selectedConvo
                    ? senderLabel(selectedConvo, replyTarget)
                    : "",
                })}
              </span>
            </span>
            <button
              type="button"
              onclick={() => (replyTarget = null)}
              aria-label={t("messages.cancelReply")}
              title={t("messages.cancelReply")}
              class="grid size-6 shrink-0 place-items-center rounded-md text-ink-faint hover:bg-panel hover:text-ink"
            >
              <X class="size-3.5" />
            </button>
          </div>
        {/if}
        <div class="flex items-center gap-2">
          <Input
            bind:value={draft}
            placeholder={t("messages.placeholder")}
            aria-label={t("messages.placeholder")}
            disabled={chatState.sending}
            class="h-9 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
          />
          <Button
            type="submit"
            size="icon"
            aria-label={t("messages.send")}
            title={t("messages.send")}
            disabled={chatState.sending || draft.trim().length === 0}
            class="size-9 shrink-0 rounded-lg"
          >
            <Send />
          </Button>
        </div>
        {#if chatState.sendError}
          <p class="mt-1 text-xs text-danger">
            {errorText("messages.sendError", chatState.sendError)}
          </p>
        {/if}
        {#if chatState.actionError}
          <p class="mt-1 text-xs text-danger">
            {errorText("messages.actionError", chatState.actionError)}
          </p>
        {/if}
      </form>
    {/if}
  {/if}

  <NewGroupDialog bind:open={newGroupOpen} />
  <JoinGroupDialog bind:open={joinGroupOpen} />
  <GroupSettingsDialog bind:open={groupSettingsOpen} convo={selectedConvo} />
</div>
