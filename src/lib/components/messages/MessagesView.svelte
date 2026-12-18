<script lang="ts">
  import { untrack } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import Bell from "@lucide/svelte/icons/bell";
  import BellOff from "@lucide/svelte/icons/bell-off";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import LogOut from "@lucide/svelte/icons/log-out";
  import LinkIcon from "@lucide/svelte/icons/link";
  import MoreHorizontal from "@lucide/svelte/icons/more-horizontal";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Reply from "@lucide/svelte/icons/reply";
  import Send from "@lucide/svelte/icons/send";
  import Settings2 from "@lucide/svelte/icons/settings-2";
  import Users from "@lucide/svelte/icons/users";
  import X from "@lucide/svelte/icons/x";
  import ChatMessageItem from "./ChatMessageItem.svelte";
  import GroupSettingsDialog from "./GroupSettingsDialog.svelte";
  import JoinGroupDialog from "./JoinGroupDialog.svelte";
  import NewGroupDialog from "./NewGroupDialog.svelte";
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
  import { errorText } from "$lib/state/errorText";
  import { t } from "$lib/state/i18n.svelte";
  import { messagesUi, selectMessagesTab } from "$lib/state/messagesUi.svelte";
  import { formatRelativeTime } from "$lib/domain/time";
  import { cn } from "$lib/domain/utils";
  import { viewport } from "$lib/state/viewport.svelte";

  let draft = $state("");
  let messageScroll = $state<HTMLDivElement | null>(null);
  let newGroupOpen = $state(false);
  let joinGroupOpen = $state(false);
  let groupSettingsOpen = $state(false);
  let replyTarget = $state<ChatMessage | null>(null);
  let seenActiveConvo = "";
  const listTab = $derived(messagesUi.listTab);
  const singlePane = $derived(viewport.narrow);
  const showList = $derived(!singlePane || !chatState.activeConvoId);
  const showThread = $derived(!singlePane || Boolean(chatState.activeConvoId));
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
    if (!ready || !isTauriRuntime()) return;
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

  function openConvo(convo: ConvoSummary): void {
    replyTarget = null;
    void loadMessages(convo.id);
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

  function closeThread(): void {
    clearActiveConvo();
    void loadConvos();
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

<main class="flex min-w-0 flex-1">
  {#if showList}
  <section
    class="flex w-full min-w-0 shrink-0 flex-col border-line lg:w-80 lg:min-w-80 lg:border-r"
  >
    <header
      class="flex h-11 shrink-0 items-center justify-between border-b border-line bg-canvas px-4"
    >
      <h1 class="text-sm font-semibold">{t("nav.messages")}</h1>
      <div class="flex items-center gap-0.5">
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("messages.newGroup")}
          title={t("messages.newGroup")}
          disabled={!isTauriRuntime() || auth.status !== "ready"}
          onclick={() => (newGroupOpen = true)}
          class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          <Users />
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("messages.joinWithLink")}
          title={t("messages.joinWithLink")}
          disabled={!isTauriRuntime() || auth.status !== "ready"}
          onclick={() => (joinGroupOpen = true)}
          class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          <LinkIcon />
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("common.refresh")}
          title={t("common.refresh")}
          disabled={chatState.status === "loading" ||
            !isTauriRuntime() ||
            auth.status !== "ready"}
          onclick={() => void loadConvos(true)}
          class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
        >
          {#if chatState.status === "loading"}
            <LoaderCircle class="animate-spin" />
          {:else}
            <RefreshCw />
          {/if}
        </Button>
      </div>
    </header>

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
          "h-7 rounded-lg px-2.5 text-xs transition-colors",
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
          "inline-flex h-7 items-center gap-1 rounded-lg px-2.5 text-xs transition-colors",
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

    <div class="flex-1 overflow-y-auto">
      {#if !isTauriRuntime() ||
        (auth.status !== "ready" && !isAuthInProgress())}
        <TimelineState message={t("timeline.signedOut")} />
      {:else if auth.status !== "ready"}
        <TimelineState loading message={t("timeline.loading")} />
      {:else if listStatus === "idle" || listStatus === "loading"}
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
                class="flex w-full items-center gap-3 border-b border-line px-4 py-3"
              >
                {@render convoAvatar(convo, "size-10")}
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
                  class="h-8 shrink-0 rounded-lg px-3 text-xs font-medium"
                >
                  {t("messages.acceptRequest")}
                </Button>
              </div>
            {:else}
              <button
                type="button"
                onclick={() => openConvo(convo)}
                class={cn(
                  "flex w-full items-center gap-3 border-b border-line px-4 py-3 text-left transition-colors hover:bg-panel-2/60",
                  convo.id === chatState.activeConvoId && "bg-panel-2",
                )}
              >
                {@render convoAvatar(convo, "size-10")}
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
  </section>
  {/if}

  {#if showThread}
  <section class="flex min-w-0 flex-1 flex-col">
    {#if selectedConvo}
      <header class="flex h-11 shrink-0 items-center border-b border-line bg-canvas">
        <div
          class="mx-auto flex h-full w-full max-w-content items-center gap-2 px-4 sm:px-6"
        >
          {#if singlePane}
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t("messages.backToList")}
              title={t("messages.backToList")}
              onclick={closeThread}
              class="size-8 shrink-0 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
            >
              <ArrowLeft />
            </Button>
          {/if}
          {#if selectedConvo}
            {@render convoAvatar(selectedConvo, "size-7")}
          {/if}
          <div class="min-w-0 flex-1 leading-tight">
            <h2 class="truncate text-sm font-semibold">
              {selectedConvo ? convoTitle(selectedConvo) : ""}
            </h2>
            {#if activeIsGroup && selectedConvo}
              <p class="truncate text-xs text-ink-faint">
                {t("messages.memberCount", {
                  count: selectedConvo.memberCount ?? selectedConvo.members.length,
                })}
              </p>
            {:else if activeMember}
              <p class="truncate text-xs text-ink-faint">
                @{activeMember.handle}
              </p>
            {/if}
          </div>
          {#if activeIsGroup}
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t("messages.groupSettings")}
              title={t("messages.groupSettings")}
              onclick={() => (groupSettingsOpen = true)}
              class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
            >
              <Settings2 />
            </Button>
          {/if}
          <DropdownMenu.Root>
            <DropdownMenu.Trigger>
              {#snippet child({ props })}
                <Button
                  {...props}
                  variant="ghost"
                  size="icon-sm"
                  aria-label={t("messages.convoMenu")}
                  title={t("messages.convoMenu")}
                  class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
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
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("common.refresh")}
            title={t("common.refresh")}
            disabled={chatState.messagesStatus === "loading" ||
              chatState.messagesStatus === "error"}
            onclick={() => void loadMessages(selectedConvo.id, true)}
            class="size-8 rounded-lg text-ink-faint hover:bg-panel-2 hover:text-ink"
          >
            {#if chatState.messagesStatus === "loading"}
              <LoaderCircle class="animate-spin" />
            {:else}
              <RefreshCw />
            {/if}
          </Button>
        </div>
      </header>

      {#if chatState.messagesStatus === "idle" ||
        chatState.messagesStatus === "loading"}
        <TimelineState loading message={t("messages.loadingMessages")} />
      {:else if chatState.messagesStatus === "error"}
        <TimelineState
          message={errorText("messages.error", chatState.messagesError)}
          onRetry={() => void loadMessages(selectedConvo.id, true)}
        />
      {:else}
        <div bind:this={messageScroll} class="flex-1 overflow-y-auto">
          <div
            class="mx-auto flex w-full max-w-content flex-col gap-2 px-6 py-4"
          >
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
              <p class="py-8 text-center text-sm text-ink-faint">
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
          class="shrink-0 border-t border-line bg-canvas px-6 py-3"
        >
          {#if replyTarget}
            <div
              class="mx-auto mb-2 flex w-full max-w-content items-center justify-between gap-2 rounded-lg border border-line bg-panel-2 px-2 py-1.5 text-xs text-ink-muted"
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
          <div class="mx-auto flex w-full max-w-content items-center gap-2">
            <Input
              bind:value={draft}
              placeholder={t("messages.placeholder")}
              aria-label={t("messages.placeholder")}
              disabled={chatState.sending}
              class="h-10 rounded-lg border-line bg-panel-2 text-sm text-ink placeholder:text-ink-faint focus-visible:border-line-strong focus-visible:ring-brand/15"
            />
            <Button
              type="submit"
              size="icon"
              aria-label={t("messages.send")}
              title={t("messages.send")}
              disabled={chatState.sending || draft.trim().length === 0}
              class="size-10 shrink-0 rounded-lg"
            >
              <Send />
            </Button>
          </div>
          {#if chatState.sendError}
            <p class="mx-auto mt-1 max-w-content text-xs text-danger">
              {errorText("messages.sendError", chatState.sendError)}
            </p>
          {/if}
          {#if chatState.actionError}
            <p class="mx-auto mt-1 max-w-content text-xs text-danger">
              {errorText("messages.actionError", chatState.actionError)}
            </p>
          {/if}
        </form>
      {/if}
    {:else}
      <TimelineState message={t("messages.select")} />
    {/if}
  </section>
  {/if}
</main>

<NewGroupDialog bind:open={newGroupOpen} />
<JoinGroupDialog bind:open={joinGroupOpen} />
<GroupSettingsDialog bind:open={groupSettingsOpen} convo={selectedConvo} />
