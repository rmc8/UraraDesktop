<script lang="ts">
  import { untrack } from "svelte";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Send from "@lucide/svelte/icons/send";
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
  } from "$lib/state/chat.svelte";
  import type { ChatMember, ConvoSummary } from "$lib/domain/chatModel";
  import { t } from "$lib/state/i18n.svelte";
  import { formatRelativeTime } from "$lib/domain/time";
  import { cn } from "$lib/domain/utils";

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

<main class="flex min-w-0 flex-1">
  <section class="flex w-80 min-w-80 shrink-0 flex-col border-r border-line">
    <header
      class="flex h-11 shrink-0 items-center justify-between border-b border-line bg-canvas px-4"
    >
      <h1 class="text-sm font-semibold">{t("nav.messages")}</h1>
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
            {@const member = otherMember(convo)}
            <button
              type="button"
              onclick={() => openConvo(convo)}
              class={cn(
                "flex w-full items-center gap-3 border-b border-line px-4 py-3 text-left transition-colors hover:bg-panel-2/60",
                convo.id === chatState.activeConvoId && "bg-panel-2",
              )}
            >
              {@render memberAvatar(member, "size-10")}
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
          {@render memberAvatar(activeMember, "size-7")}
          <div class="min-w-0 flex-1 leading-tight">
            <h2 class="truncate text-sm font-semibold">
              {memberName(activeMember)}
            </h2>
            {#if activeMember}
              <p class="truncate text-xs text-ink-faint">
                @{activeMember.handle}
              </p>
            {/if}
          </div>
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
                {@const own = message.senderDid === auth.account?.did}
                <div class={own ? "flex justify-end" : "flex justify-start"}>
                  <div
                    class={cn(
                      "max-w-[75%] rounded-xl border px-3 py-2 text-sm leading-relaxed",
                      own
                        ? "rounded-br-sm border-line bg-panel text-ink"
                        : "rounded-bl-sm border-line bg-panel-2 text-ink",
                    )}
                  >
                    <p class="whitespace-pre-wrap break-words">
                      {message.text}
                    </p>
                    <p class="mt-1 text-xs tabular-nums text-ink-faint">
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
        </form>
      {/if}
    {:else}
      <TimelineState message={t("messages.select")} />
    {/if}
  </section>
</main>
