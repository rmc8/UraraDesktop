<script lang="ts">
  import { untrack } from "svelte";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Send from "@lucide/svelte/icons/send";
  import Settings2 from "@lucide/svelte/icons/settings-2";
  import Users from "@lucide/svelte/icons/users";
  import ChatMessageItem from "./ChatMessageItem.svelte";
  import GroupSettingsDialog from "./GroupSettingsDialog.svelte";
  import NewGroupDialog from "./NewGroupDialog.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import {
    chatState,
    loadConvos,
    loadMessages,
    loadMoreConvos,
    loadMoreMessages,
    sendChatMessage,
    toggleMessageReaction,
  } from "$lib/state/chat.svelte";
  import {
    isGroupConvo,
    type ChatMember,
    type ChatMessage,
    type ConvoSummary,
  } from "$lib/domain/chatModel";
  import { t } from "$lib/state/i18n.svelte";
  import { formatRelativeTime } from "$lib/domain/time";
  import { cn } from "$lib/domain/utils";

  let draft = $state("");
  let messageScroll = $state<HTMLDivElement | null>(null);
  let newGroupOpen = $state(false);
  let groupSettingsOpen = $state(false);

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

  $effect(() => {
    const ready = auth.status === "ready" && Boolean(auth.account);
    void auth.selection;
    if (!ready || !isTauriRuntime()) return;
    untrack(() => {
      if (chatState.status === "idle") void loadConvos();
    });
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
    void loadMessages(convo.id);
  }

  async function submitMessage(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!draft.trim() || chatState.sending) return;
    const ok = await sendChatMessage(draft);
    if (ok) draft = "";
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
  <section class="flex w-80 min-w-80 shrink-0 flex-col border-r border-line">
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

    <div class="flex-1 overflow-y-auto">
      {#if !isTauriRuntime() ||
        (auth.status !== "ready" && !isAuthInProgress())}
        <TimelineState message={t("timeline.signedOut")} />
      {:else if auth.status !== "ready"}
        <TimelineState loading message={t("timeline.loading")} />
      {:else if chatState.status === "idle" || chatState.status === "loading"}
        <TimelineState loading message={t("messages.loading")} />
      {:else if chatState.status === "error"}
        <TimelineState
          message={t("messages.listError", {
            detail: chatState.error?.detail ?? "",
          })}
          onRetry={() => void loadConvos(true)}
        />
      {:else if chatState.convos.length === 0}
        <TimelineState message={t("messages.empty")} />
      {:else}
        <div>
          {#each chatState.convos as convo (convo.id)}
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
                  <span class="truncate text-sm font-medium">
                    {convoTitle(convo)}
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
          {/each}
          {#if chatState.cursor}
            <div class="flex justify-center px-4 py-3">
              <Button
                variant="ghost"
                size="sm"
                disabled={chatState.loadingMore}
                onclick={() => void loadMoreConvos()}
                class="h-7 rounded-lg px-2 text-xs text-ink-faint hover:text-ink"
              >
                {#if chatState.loadingMore}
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

  <section class="flex min-w-0 flex-1 flex-col">
    {#if selectedConvo}
      <header class="flex h-11 shrink-0 items-center border-b border-line bg-canvas">
        <div
          class="mx-auto flex h-full w-full max-w-content items-center gap-2 px-6"
        >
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
          message={t("messages.error", {
            detail: chatState.messagesError?.detail ?? "",
          })}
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
                />
              {/each}
            {/if}

            {#if chatState.messagesLoadMoreError}
              <p class="text-center text-xs text-danger">
                {t("messages.error", {
                  detail: chatState.messagesLoadMoreError.detail ?? "",
                })}
              </p>
            {/if}
          </div>
        </div>

        <form
          onsubmit={submitMessage}
          class="shrink-0 border-t border-line bg-canvas px-6 py-3"
        >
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
              {t("messages.sendError", {
                detail: chatState.sendError.detail ?? "",
              })}
            </p>
          {/if}
          {#if chatState.actionError}
            <p class="mx-auto mt-1 max-w-content text-xs text-danger">
              {t("messages.actionError", {
                detail: chatState.actionError.detail ?? "",
              })}
            </p>
          {/if}
        </form>
      {/if}
    {:else}
      <TimelineState message={t("messages.select")} />
    {/if}
  </section>
</main>

<NewGroupDialog bind:open={newGroupOpen} />
<GroupSettingsDialog bind:open={groupSettingsOpen} convo={selectedConvo} />
