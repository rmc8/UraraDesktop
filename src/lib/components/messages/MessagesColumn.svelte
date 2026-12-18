<script lang="ts">
  import { untrack } from "svelte";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import Send from "@lucide/svelte/icons/send";
  import DeckColumnHeader from "../deck/DeckColumnHeader.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { Avatar, AvatarFallback, AvatarImage } from "$lib/components/ui/avatar";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import {
    chatState,
    clearActiveConvo,
    loadConvos,
    loadMessages,
    loadMoreConvos,
    loadMoreMessages,
    sendChatMessage,
    type ChatMember,
    type ConvoSummary,
  } from "$lib/state/chat.svelte";
  import { columnWidth, type DeckUtilityColumn } from "$lib/state/deck.svelte";
  import { t } from "$lib/state/i18n.svelte";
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

  const selectedConvo = $derived(
    chatState.convos.find((convo) => convo.id === chatState.activeConvoId) ??
      null,
  );
  const activeMember = $derived(
    selectedConvo ? otherMember(selectedConvo) : null,
  );
  const lastMessageId = $derived(chatState.messages.at(-1)?.id ?? null);
  const showThread = $derived(Boolean(chatState.activeConvoId));

  $effect(() => {
    const ready = auth.status === "ready" && Boolean(auth.account);
    void auth.selection;
    if (preview || !ready || !isTauriRuntime()) return;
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

  function refresh() {
    if (preview) return;
    if (chatState.activeConvoId) {
      void loadMessages(chatState.activeConvoId, true);
    } else {
      void loadConvos(true);
    }
  }

  function closeThread() {
    clearActiveConvo();
    void loadConvos();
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

<div
  data-column-id={column.id}
  style={`width:${width}px;min-width:${width}px`}
  class="flex shrink-0 flex-col border-r border-line last:border-r-0"
>
  <DeckColumnHeader
    {column}
    {index}
    title={showThread && selectedConvo
      ? memberName(activeMember)
      : t("nav.messages")}
    count={!showThread && chatState.status === "ready"
      ? chatState.convos.length
      : null}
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
      use:scrollMemory={scrollKey}
      class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto"
    >
      {#if chatState.status === "idle" || chatState.status === "loading"}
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
            {@const member = otherMember(convo)}
            <button
              type="button"
              onclick={() => void loadMessages(convo.id)}
              class={cn(
                "flex w-full items-center gap-2.5 border-b border-line px-4 py-3 text-left transition-colors hover:bg-panel-2/60",
                convo.id === chatState.activeConvoId && "bg-panel-2",
              )}
            >
              {@render memberAvatar(member, "size-9")}
              <span class="min-w-0 flex-1">
                <span class="flex items-baseline justify-between gap-2">
                  <span class="truncate text-sm font-medium">
                    {memberName(member)}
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
                    <span
                      class="min-w-5 shrink-0 rounded-full bg-brand-soft px-1.5 text-center font-mono text-[10px] leading-5 tabular-nums text-brand"
                    >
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
  {:else}
    <div
      class="flex h-11 shrink-0 items-center gap-2 border-b border-line bg-canvas px-2"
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
      {@render memberAvatar(activeMember, "size-7")}
      <span class="min-w-0 flex-1 leading-tight">
        <span class="block truncate text-sm font-medium">
          {memberName(activeMember)}
        </span>
        {#if activeMember}
          <span class="block truncate text-xs text-ink-faint">
            @{activeMember.handle}
          </span>
        {/if}
      </span>
    </div>

    {#if chatState.messagesStatus === "idle" ||
      chatState.messagesStatus === "loading"}
      <TimelineState loading message={t("messages.loadingMessages")} />
    {:else if chatState.messagesStatus === "error"}
      <TimelineState
        message={t("messages.error", {
          detail: chatState.messagesError?.detail ?? "",
        })}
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
              {@const own = message.senderDid === auth.account?.did}
              <div class={own ? "flex justify-end" : "flex justify-start"}>
                <div
                  class={cn(
                    "max-w-[85%] rounded-xl border px-3 py-2 text-sm leading-relaxed",
                    own
                      ? "rounded-br-sm border-brand/20 bg-brand-soft text-ink"
                      : "rounded-bl-sm border-line bg-panel-2 text-ink",
                  )}
                >
                  <p class="whitespace-pre-wrap break-words">
                    {message.text}
                  </p>
                  <p class="mt-1 text-[10px] tabular-nums text-ink-faint">
                    {formatRelativeTime(message.sentAt)}
                  </p>
                </div>
              </div>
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
        class="shrink-0 border-t border-line bg-canvas px-3 py-2.5"
      >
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
            {t("messages.sendError", {
              detail: chatState.sendError.detail ?? "",
            })}
          </p>
        {/if}
      </form>
    {/if}
  {/if}
</div>
