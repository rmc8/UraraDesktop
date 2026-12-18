<script lang="ts">
  import { untrack } from "svelte";
  import Bell from "@lucide/svelte/icons/bell";
  import BellOff from "@lucide/svelte/icons/bell-off";
  import DeckColumnHeader from "../deck/DeckColumnHeader.svelte";
  import PostCard from "../post/PostCard.svelte";
  import TimelineState from "../post/TimelineState.svelte";
  import { auth, isAuthInProgress, isTauriRuntime } from "$lib/state/auth.svelte";
  import { columnWidth, type DeckThreadColumn } from "$lib/domain/deckModel";
  import { t } from "$lib/state/i18n.svelte";
  import { accountScrollKey, scrollMemory } from "$lib/domain/scrollMemory";
  import {
    loadThreadColumn,
    threadColumnState,
  } from "$lib/state/thread.svelte";
  import {
    isThreadMuted,
    threadMuteState,
    toggleThreadMute,
  } from "$lib/state/threadMute.svelte";
  import { errorText } from "$lib/state/errorText";
  import type { ThreadReply } from "$lib/domain/threadModel";

  let {
    column,
    index,
    preview = false,
  }: { column: DeckThreadColumn; index: number; preview?: boolean } = $props();

  const threadSlot = $derived(threadColumnState(column.id));
  const rootUri = $derived(
    threadSlot.parents[0]?.id ?? threadSlot.focus?.id ?? column.target,
  );
  const muted = $derived(isThreadMuted(rootUri));
  const width = $derived(columnWidth(column));
  const scrollKey = $derived(
    accountScrollKey(auth.account?.did, `column:${column.id}`),
  );

  $effect(() => {
    const target = column.target;
    const status = auth.status;
    void auth.selection;
    if (preview || !isTauriRuntime() || status !== "ready" || !target) return;
    untrack(() => void loadThreadColumn(column.id, target));
  });
</script>

{#snippet replyTree(reply: ThreadReply, depth: number)}
  <div class={depth > 0 ? "ml-2 border-l border-line pl-1" : ""}>
    <PostCard post={reply.post} compact />
    {#each reply.replies as child (child.post.id)}
      {@render replyTree(child, depth + 1)}
    {/each}
  </div>
{/snippet}

<div
  data-column-id={column.id}
  style={`width:${width}px;min-width:${width}px`}
  class="flex shrink-0 flex-col border-r border-line last:border-r-0"
>
  <DeckColumnHeader
    {column}
    {index}
    title={t("thread.title")}
    count={threadSlot.status === "ready" ? threadSlot.replies.length : null}
    {preview}
    refresh={() => void loadThreadColumn(column.id, column.target, true)}
    refreshing={threadSlot.status === "loading"}
  />

  <div
    use:scrollMemory={scrollKey}
    class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto"
  >
    {#if preview ||
      !isTauriRuntime() ||
      (auth.status !== "ready" && !isAuthInProgress())}
      <TimelineState message={t("timeline.signedOut")} />
    {:else if auth.status !== "ready"}
      <TimelineState loading message={t("timeline.loading")} />
    {:else if threadSlot.status === "idle" || threadSlot.status === "loading"}
      <TimelineState loading message={t("thread.loading")} />
    {:else if threadSlot.status === "error"}
      <TimelineState
        message={t("thread.error", {
          detail: threadSlot.error?.detail ?? "",
        })}
        onRetry={() =>
          void loadThreadColumn(column.id, column.target, true)}
      />
    {:else if threadSlot.focus}
      {#if muted}
        <div
          class="flex items-center justify-between gap-2 border-b border-line bg-panel-2/60 px-4 py-2 text-xs text-ink-muted"
        >
          <span>{t("thread.muted")}</span>
          <button
            type="button"
            disabled={threadMuteState.pending === rootUri}
            onclick={() => void toggleThreadMute(rootUri)}
            class="rounded-md px-1.5 py-0.5 text-xs transition-colors hover:text-ink"
          >
            {t("thread.unmute")}
          </button>
        </div>
      {/if}
      {#if threadMuteState.error}
        <p class="border-b border-line px-4 py-2 text-xs text-danger">
          {errorText("thread.muteError", threadMuteState.error)}
        </p>
      {/if}
      {#if threadSlot.parents.length > 0}
        <div>
          {#each threadSlot.parents as parent (parent.id)}
            <PostCard post={parent} compact />
          {/each}
        </div>
      {/if}
      <div class="flex items-center justify-end border-b border-line px-3 py-1.5">
        <button
          type="button"
          disabled={threadMuteState.pending === rootUri || auth.status !== "ready"}
          onclick={() => void toggleThreadMute(rootUri)}
          class="inline-flex items-center gap-1.5 rounded-md px-2 py-1 text-xs text-ink-muted transition-colors hover:bg-panel-2 hover:text-ink"
        >
          {#if muted}
            <Bell class="size-3.5" />
            {t("thread.unmute")}
          {:else}
            <BellOff class="size-3.5" />
            {t("thread.mute")}
          {/if}
        </button>
      </div>
      <div class="border-b border-line bg-panel-2/30">
        <PostCard post={threadSlot.focus} compact />
      </div>
      {#if threadSlot.replies.length > 0}
        <div>
          <h2
            class="border-b border-line px-4 py-2.5 text-xs font-medium text-ink-faint"
          >
            {t("thread.replies")}
          </h2>
          {#each threadSlot.replies as reply (reply.post.id)}
            {@render replyTree(reply, 0)}
          {/each}
        </div>
      {/if}
    {:else}
      <TimelineState message={t("thread.unavailable")} />
    {/if}
  </div>
</div>
