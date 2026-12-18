<script lang="ts">
  import Copy from "@lucide/svelte/icons/copy";
  import Reply from "@lucide/svelte/icons/reply";
  import SmilePlus from "@lucide/svelte/icons/smile-plus";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import { copyToClipboard } from "$lib/domain/clipboard";
  import {
    groupReactions,
    QUICK_REACTIONS,
    type ChatMessage,
  } from "$lib/domain/chatModel";
  import { formatRelativeTime } from "$lib/domain/time";
  import { cn } from "$lib/domain/utils";
  import { auth } from "$lib/state/auth.svelte";
  import { t } from "$lib/state/i18n.svelte";

  let {
    message,
    own,
    senderLabel = "",
    showSender = false,
    reacting = null,
    onToggleReaction,
    onReply,
    onDelete,
  }: {
    message: ChatMessage;
    own: boolean;
    senderLabel?: string;
    showSender?: boolean;
    reacting?: string | null;
    onToggleReaction: (message: ChatMessage, value: string) => void;
    onReply?: (message: ChatMessage) => void;
    onDelete?: (message: ChatMessage) => void;
  } = $props();

  let pickerOpen = $state(false);
  let copied = $state(false);
  const myDid = $derived(auth.account?.did);
  const reactions = $derived(groupReactions(message.reactions, myDid));

  async function copyText(): Promise<void> {
    if (await copyToClipboard(message.text)) {
      copied = true;
      setTimeout(() => (copied = false), 1500);
    }
  }
</script>

<div class={own ? "flex justify-end" : "flex justify-start"}>
  <div
    class={cn(
      "flex min-w-0 flex-col",
      own ? "items-end" : "items-start",
      "max-w-[85%]",
    )}
  >
    {#if showSender && !own && senderLabel}
      <span class="mb-1 px-1 text-xs text-ink-faint">{senderLabel}</span>
    {/if}
    <div
      class={cn(
        "rounded-xl border px-3 py-2 text-sm leading-relaxed",
        own
          ? "rounded-br-sm border-line bg-panel text-ink"
          : "rounded-bl-sm border-line bg-panel-2 text-ink",
      )}
    >
      {#if message.replyTo}
        <div
          class="mb-1.5 rounded-md border border-line bg-panel-2/60 px-2 py-1 text-xs text-ink-muted"
        >
          {#if message.replyTo.unavailable === "beforeJoin"}
            <span class="text-ink-faint">{t("messages.replyBeforeJoin")}</span>
          {:else if message.replyTo.unavailable === "deleted"}
            <span class="text-ink-faint">{t("messages.replyDeleted")}</span>
          {:else if message.replyTo.text}
            <span class="line-clamp-2 whitespace-pre-wrap break-words">
              {message.replyTo.text}
            </span>
          {/if}
        </div>
      {/if}
      <p class="whitespace-pre-wrap break-words">{message.text}</p>
      <p class="mt-1 text-xs tabular-nums text-ink-faint">
        {formatRelativeTime(message.sentAt)}
      </p>
    </div>

    <div class="mt-1 flex flex-wrap items-center gap-1 px-1">
      {#each reactions as reaction (reaction.value)}
        {@const pending = reacting === `${message.id}:${reaction.value}`}
        <button
          type="button"
          disabled={pending}
          aria-pressed={reaction.mine}
          onclick={() => onToggleReaction(message, reaction.value)}
          class={cn(
            "inline-flex h-6 items-center gap-1 rounded-md border px-1.5 text-xs tabular-nums transition-colors disabled:opacity-60",
            reaction.mine
              ? "border-brand/40 bg-brand-soft text-brand"
              : "border-line bg-panel text-ink-muted hover:bg-panel-2 hover:text-ink",
          )}
        >
          <span aria-hidden="true">{reaction.value}</span>
          {#if reaction.count > 1}
            <span>{reaction.count}</span>
          {/if}
        </button>
      {/each}
      <button
        type="button"
        onclick={() => (pickerOpen = !pickerOpen)}
        aria-label={t("messages.react")}
        title={t("messages.react")}
        aria-expanded={pickerOpen}
        class="grid size-6 place-items-center rounded-md text-ink-faint transition-colors hover:bg-panel-2 hover:text-ink"
      >
        <SmilePlus />
      </button>
      {#if onReply}
        <button
          type="button"
          onclick={() => onReply(message)}
          aria-label={t("messages.reply")}
          title={t("messages.reply")}
          class="grid size-6 place-items-center rounded-md text-ink-faint transition-colors hover:bg-panel-2 hover:text-ink"
        >
          <Reply />
        </button>
      {/if}
      <button
        type="button"
        onclick={() => void copyText()}
        aria-label={t("post.copyText")}
        title={copied ? t("post.copied") : t("post.copyText")}
        class="grid size-6 place-items-center rounded-md text-ink-faint transition-colors hover:bg-panel-2 hover:text-ink"
      >
        <Copy />
      </button>
      {#if own && onDelete}
        <button
          type="button"
          onclick={() => onDelete(message)}
          aria-label={t("messages.deleteForSelf")}
          title={t("messages.deleteForSelf")}
          class="grid size-6 place-items-center rounded-md text-ink-faint transition-colors hover:bg-panel-2 hover:text-danger"
        >
          <Trash2 />
        </button>
      {/if}
    </div>

    {#if pickerOpen}
      <div
        class="mt-1 flex flex-wrap gap-1 rounded-lg border border-line bg-panel p-1"
      >
        {#each QUICK_REACTIONS as emoji (emoji)}
          <button
            type="button"
            onclick={() => {
              pickerOpen = false;
              onToggleReaction(message, emoji);
            }}
            aria-label={t("messages.reactWith", { emoji })}
            class="grid size-7 place-items-center rounded-md text-base transition-colors hover:bg-panel-2"
          >
            <span aria-hidden="true">{emoji}</span>
          </button>
        {/each}
      </div>
    {/if}
  </div>
</div>
